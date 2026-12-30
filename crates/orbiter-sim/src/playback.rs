//! Shows a recorded flight again: every ship goes where its samples say, and does what was
//! written down.
//!
//! Port of: Src/Orbiter/FlightRecorder.cpp, Src/Orbiter/SuperVessel.cpp
//!
//! Everything else goes on as usual. The planets move, doors need their time, displays
//! show what they always show, and a ship without a track flies by itself. When the
//! track of a ship ends, it flies on from there.

use std::collections::BTreeMap;
use std::iter::once;
use std::mem;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use orbiter_core::composite::carried;
use orbiter_core::constants::DAY;
use orbiter_core::frames::Frame;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::recording::{Cut, Event, Recording, Track, leg_at};
use orbiter_core::rigid::Turning;
use orbiter_core::scenario::{self, Notes, Relative, Whereabouts};
use orbiter_core::settings;
use orbiter_core::system::Spin;

use crate::attachments::{AttachedTo, follow};
use crate::celestials::{Rotation, Sky};
use crate::collisions::{collide, destroy};
use crate::composites::{Company, FliesWith, company_of, fly_together, lead_of};
use crate::cues::{happen, show_altitude};
use crate::docking::catch;
use crate::engines::parts_with;
use crate::feet::come_down;
use crate::ground::Landed;
use crate::jump::{Moves, Way, jump};
use crate::loading::add;
use crate::modules::Moment;
use crate::pilot::Focus;
use crate::recorder::{Wishes, record};
use crate::session::EndFlight;
use crate::ships::{Ship, Voyage};
use crate::turning::Turner;
use crate::vessels::{Throttle, ThrusterGroup};
use crate::{Clock, SimStep, StepPhase};

// ANCHOR: film
/// A recorded flight that is being shown. Without this resource, nobody shows one.
#[derive(Resource, Debug)]
pub struct Film {
    /// What the clock shows at time 0 of the recording.
    start: f64,
    /// The time at which nothing is left to show.
    end: f64,
    /// What happens to no ship in particular.
    events: Events,
    /// The tracks of ships that do not exist yet.
    waiting: BTreeMap<String, Track>,
    /// The text on the screen.
    pub caption: Caption,
    /// The time warp that the recording had.
    pub warp: f64,
    /// The ship in which the pilot of the recording sat, if it has changed.
    focus: Option<String>,
    /// Where the camera shall go. Whoever moves it takes them out of here.
    cuts: Vec<Cut>,
    /// A date to which the world shall jump after this step.
    leap: Option<f64>,
    /// Whether the recording wants the program to end.
    pub wants_end: bool,
}

/// What happens, in the order of time, and how much of it has happened.
#[derive(Clone, Debug, Default)]
struct Events {
    all: Vec<(f64, Event)>,
    next: usize,
}

impl Events {
    fn new(all: Vec<(f64, Event)>) -> Self {
        Self { all, next: 0 }
    }

    /// Everything that has happened until a time and was not yet asked for.
    fn until(&mut self, time: f64) -> &[(f64, Event)] {
        let coming = &self.all[self.next..];
        let count = coming.iter().take_while(|(at, _)| *at <= time).count();
        let due = self.next..self.next + count;
        self.next = due.end;
        &self.all[due]
    }
}

/// A ship that follows its track. Neither engines nor the ground can move it, and it
/// listens to nobody else. C++: `Vessel::bFRplayback`.
#[derive(Component, Debug)]
pub struct Playing {
    track: Track,
    events: Events,
}

impl From<Track> for Playing {
    fn from(mut track: Track) -> Self {
        let events = Events::new(mem::take(&mut track.events));
        Self { track, events }
    }
}
// ANCHOR_END: film

// ANCHOR: caption
/// A text on the screen. C++: `ScreenAnnotation`.
#[derive(Clone, Debug, PartialEq)]
pub struct Caption {
    /// The text. It is empty if there is nothing to say.
    pub text: String,
    /// Left, top, right and bottom, as parts of the picture.
    pub place: [f64; 4],
    /// Red, green and blue.
    pub color: [f64; 3],
    /// Its size. 1 is usual.
    pub size: f64,
}

impl Default for Caption {
    fn default() -> Self {
        Self {
            text: String::new(),
            place: [0.1, 0.1, 0.5, 0.6],
            color: [1.0, 0.7, 0.2],
            size: 1.0,
        }
    }
}
// ANCHOR_END: caption

impl Film {
    /// The time of the recording, in seconds.
    pub fn time(&self, clock: &Clock) -> f64 {
        clock.now() - self.start
    }

    /// The time at which it ends.
    pub fn end(&self) -> f64 {
        self.end
    }

    /// Everything that happens to no ship in particular, such as the notes.
    pub fn events(&self) -> &[(f64, Event)] {
        &self.events.all
    }

    /// Exchanges it while the film runs. C++: `Orbiter::FRecorder_RescanPlayback`.
    pub fn set_events(&mut self, events: Vec<(f64, Event)>, clock: &Clock) {
        self.events = Events::new(events);
        self.caption = Caption::default();
        // What was before now has happened already, but its text may still be there.
        let time = self.time(clock);
        for (_, event) in self.events.until(time) {
            self.caption.obey(event);
        }
    }

    /// Where the camera shall go, one place after the other.
    pub fn take_cuts(&mut self) -> Vec<Cut> {
        mem::take(&mut self.cuts)
    }
}

impl Caption {
    /// Changes the text as an event wants it.
    fn obey(&mut self, event: &Event) {
        match event {
            Event::Note(text) => self.text.clone_from(text),
            Event::NoteOff => self.text.clear(),
            Event::NotePlace(place) => self.place = *place,
            Event::NoteColor(color) => self.color = *color,
            Event::NoteSize(size) => self.size = *size,
            _ => {}
        }
    }
}

// ANCHOR: show
/// Begins to show a recording. `is_in_it` says which of the ships of this world follow
/// their tracks. The others fly by themselves.
/// C++: `Orbiter::FRecorder_OpenPlayback`, `Vessel::FRecorder_Read`.
pub fn show(world: &mut World, mut film: Recording, is_in_it: &dyn Fn(&str) -> bool) {
    let end = film.end();
    let mut ships = world.query_filtered::<(Entity, &Name), With<Ship>>();
    let ships: Vec<_> = ships.iter(world).map(|(e, n)| (e, n.to_string())).collect();
    for (ship, name) in ships {
        if let Some(track) = film.tracks.remove(&name)
            && is_in_it(&name)
        {
            world.entity_mut(ship).insert(Playing::from(track));
        }
    }
    let clock = world.resource::<Clock>();
    let film = Film {
        start: clock.now(),
        end,
        events: Events::new(film.events),
        waiting: film.tracks,
        caption: Caption::default(),
        warp: clock.warp(),
        focus: None,
        cuts: Vec::new(),
        leap: None,
        wants_end: false,
    };
    world.insert_resource(film);
}

/// Ends the film. All ships fly on from where they are. C++: `Orbiter::EndPlayback`.
pub fn stop(world: &mut World) {
    let mut ships = world.query_filtered::<Entity, With<Playing>>();
    for ship in ships.iter(world).collect::<Vec<_>>() {
        hand_over(world, ship);
    }
    world.remove_resource::<Film>();
}
// ANCHOR_END: show

/// Whether somebody else decides what this ship does.
pub fn is_playing(world: &World, ship: Entity) -> bool {
    world.get::<Playing>(ship).is_some()
}

// ANCHOR: hand_over
/// Gives a ship back to the laws of motion.
fn hand_over(world: &mut World, ship: Entity) {
    world.entity_mut(ship).remove::<Playing>();
    show_altitude(world, ship);
    if lead_of(world, ship) == ship && company_of(world, ship).len() == 1 {
        come_down(world, ship);
    }
    // Nobody holds the stick any more. The levers of the large engines stay.
    for part in parts_with::<ThrusterGroup>(world, ship) {
        let group = world.get::<ThrusterGroup>(part).cloned();
        let Some(ThrusterGroup { kind, thrusters }) = group else {
            continue;
        };
        if !kind.turns() && !kind.moves() {
            continue;
        }
        for thruster in thrusters {
            if let Some(mut throttle) = world.get_mut::<Throttle>(thruster) {
                throttle.lever = 0.0;
            }
        }
    }
}

/// Before every step, hands over the ships whose tracks end in it.
// DIVERGES: the original ends the film for all ships with the first track that ends.
fn relieve(world: &mut World, ships: &mut QueryState<(Entity, &Playing), With<Ship>>) {
    let Some(film) = world.get_resource::<Film>() else {
        return;
    };
    let time = world.resource::<Clock>().next() - film.start;
    let is_over = time > film.end;
    let ends = |playing: &Playing| playing.track.end().is_none_or(|end| time > end);
    let ending: Vec<_> = ships
        .iter(world)
        .filter(|(_, playing)| ends(playing))
        .map(|(ship, _)| ship)
        .collect();
    for ship in ending {
        // Ships that are docked to each other move as one, and end as one.
        let lead = lead_of(world, ship);
        if lead == ship || !is_playing(world, lead) {
            for ship in company_of(world, lead) {
                if is_playing(world, ship) {
                    hand_over(world, ship);
                }
            }
        }
    }
    if is_over {
        stop(world);
    }
}
// ANCHOR_END: hand_over

/// Finds bodies by their names.
#[derive(SystemParam)]
struct Planets<'w, 's> {
    sky: Option<Res<'w, Sky>>,
    bodies: Query<'w, 's, (Entity, &'static Name, &'static Rotation)>,
}

impl Planets<'_, '_> {
    fn find(&self, body: &str) -> Option<(Entity, Spin)> {
        let sky = self.sky.as_ref()?;
        let mut bodies = self.bodies.iter_many(sky.entities()).flatten();
        let (body, _, rotation) = bodies.find(|(_, name, _)| name.as_str() == body)?;
        Some((body, rotation.0))
    }
}

// ANCHOR: play
/// A ship whose place comes from its track.
type Shown = (
    With<Ship>,
    Without<Landed>,
    Without<FliesWith>,
    Without<AttachedTo>,
);

/// Puts the ships of the film, and everybody who is docked to them, to where they were.
/// C++: `Vessel::FRecorder_Play`.
fn play(
    clock: Res<Clock>,
    film: Option<Res<Film>>,
    mut voyage: Voyage,
    planets: Planets,
    leads: Query<(Entity, &Playing, Option<&Company>), Shown>,
    rides: Query<&FliesWith>,
    mut ships: Query<Turner, With<Ship>>,
) {
    let Some(film) = film else { return };
    let time = clock.next() - film.start;
    let start = clock.next_date() - time / DAY;
    let find = |body: &str| planets.find(body);
    for (lead, playing, company) in &leads {
        let Some((body, state, turning)) = motion(&playing.track, time, start, &find)
        else {
            continue;
        };
        let others = company.into_iter().flat_map(Company::iter);
        let others =
            others.filter_map(|ship| Some((ship, rides.get(ship).ok()?.frame)));
        for (ship, frame) in once((lead, Frame::default())).chain(others) {
            let (state, turning) = carried((state, turning), &frame);
            if let Ok(mut ship) = ships.get_mut(ship)
                && let Some(flight) = voyage.flight_around(body, state)
            {
                ship.next.0 = turning;
                let flight = flight.from_strongest(voyage.field());
                voyage.end(&mut ship.traveler, flight);
            }
        }
    }
}
// ANCHOR_END: play

// ANCHOR: motion
/// Where a ship was at a time, as seen from a body, and how it turned.
fn motion(
    track: &Track,
    time: f64,
    start: f64,
    find: &impl Fn(&str) -> Option<(Entity, Spin)>,
) -> Option<(Entity, StateVector, Turning)> {
    /// The spin follows from the attitude so many seconds before, and from the one now.
    const SHORT: f64 = 0.01;
    let leg = &track.path[leg_at(&track.path, time)?];
    let (body, spin) = find(&leg.body)?;
    let state = leg.state_at(time, start, &spin)?;
    let turns = leg_at(&track.turns, time).map(|leg| &track.turns[leg]);
    let attitude = |time: f64| -> Option<DQuat> {
        let turns = turns?;
        let (_, spin) = find(&turns.body)?;
        let place = leg.state_at(time, start, &spin)?.position;
        turns.attitude_at(time, start, &spin, place)
    };
    let turning = attitude(time).map(|now| {
        let before = attitude(time - SHORT).unwrap_or(now);
        Turning {
            attitude: now,
            spin: spin_between(before, now) / SHORT,
        }
    });
    Some((body, state, turning.unwrap_or_default()))
}

/// The turn that leads from one attitude to another one, in the axes of the ship.
fn spin_between(before: DQuat, after: DQuat) -> DVec3 {
    let turn = before.inverse() * after;
    // The shorter one of the two ways.
    let turn = if turn.w < 0.0 { -turn } else { turn };
    -turn.to_scaled_axis()
}
// ANCHOR_END: motion

// ANCHOR: tell
/// After every step, lets everything happen that is due.
/// C++: `Vessel::FRecorder_PlayEvent`, `Orbiter::FRecorder_Play`.
pub(crate) fn tell(world: &mut World) {
    world.try_resource_scope(|world, mut film: Mut<Film>| {
        let time = world.resource::<Clock>().next() - film.start;
        film.tell(world, time);
    });
}
// ANCHOR_END: tell

impl Film {
    // ANCHOR: due
    fn tell(&mut self, world: &mut World, time: f64) {
        self.bear(world, time);
        let mut ships = world.query::<(Entity, &Name, &mut Playing)>();
        let mut due: Vec<_> = ships
            .iter_mut(world)
            .flat_map(|(ship, name, mut playing)| {
                let events = playing.events.until(time).to_vec();
                let name = name.to_string();
                events
                    .into_iter()
                    .map(move |event| (name.clone(), ship, event))
            })
            .collect();
        // In the order of time, and at the same time in that of the names.
        due.sort_by(|(name, _, (at, _)), (other, _, (other_at, _))| {
            at.total_cmp(other_at).then_with(|| name.cmp(other))
        });
        for (_, ship, event) in due {
            // Something that happened before may have taken the ship away.
            if world.get_entity(ship).is_err() {
                continue;
            }
            match &event.1 {
                Event::Gone => destroy(world, ship),
                _ => happen(world, ship, &event, self.start),
            }
            // Old recordings have notes in the files of ships.
            self.obey(world, &event.1);
        }
        for (_, event) in self.events.until(time).to_vec() {
            self.obey(world, &event);
        }
    }
    // ANCHOR_END: due

    // ANCHOR: obey
    /// Does what concerns no ship in particular. C++: `Orbiter::FRecorder_Play`.
    fn obey(&mut self, world: &mut World, event: &Event) {
        let Wishes(wishes) = world.resource::<Wishes>().clone();
        match event {
            Event::Warp(factor, delay) => {
                self.warp = *factor;
                if wishes.replay_warp {
                    world.resource_mut::<Clock>().set_warp(*factor, *delay);
                }
            }
            Event::Focus(name) => {
                self.focus = Some(name.clone());
                if wishes.replay_focus {
                    sit_down(world, name);
                }
            }
            Event::Camera(cut) if wishes.replay_camera => self.cuts.push(cut.clone()),
            Event::Jump(time) => {
                let clock = world.resource::<Clock>();
                let away = self.start + time - clock.next();
                if away > 0.0 {
                    self.leap = Some(clock.next_date() + away / DAY);
                }
            }
            Event::End => self.wants_end = true,
            _ => self.caption.obey(event),
        }
    }
    // ANCHOR_END: obey

    // ANCHOR: bear
    /// Gives their tracks to ships that begin to exist now. If nothing else has made them,
    /// this does it.
    fn bear(&mut self, world: &mut World, time: f64) {
        let start = world.resource::<Clock>().next_date() - time / DAY;
        let begins = |track: &Track| {
            let begin = track.path.first().and_then(|leg| leg.samples.first());
            begin.is_some_and(|(begin, _)| *begin <= time)
        };
        let coming: Vec<_> = self.waiting.extract_if(.., |_, it| begins(it)).collect();
        for (name, track) in coming {
            let ship = ship_named(world, &name).or_else(|| {
                let find = |body: &str| body_named(world, body);
                let (center, state, _) = motion(&track, time, start, &find)?;
                let class = track.events.iter().find_map(|(_, event)| match event {
                    Event::Born(class) => Some(class.clone()),
                    _ => None,
                });
                let ship = scenario::Ship {
                    name: name.clone(),
                    class: class?,
                    place: Whereabouts::Orbiting {
                        body: world.get::<Name>(center)?.to_string(),
                        relative: Some(Relative::State(state)),
                    },
                    partners: Vec::new(),
                    notes: Notes::default(),
                };
                add(world, ship).ok()
            });
            match ship {
                Some(ship) => {
                    world.entity_mut(ship).insert(Playing::from(track));
                }
                None => {
                    self.waiting.insert(name, track);
                }
            }
        }
    }
    // ANCHOR_END: bear
}

/// The pilot sits in the ship with this name, if there is one.
fn sit_down(world: &mut World, name: &str) {
    if let Some(ship) = ship_named(world, name) {
        world.insert_resource(Focus(Some(ship)));
    }
}

// ANCHOR: choose
/// Changes the wishes, also in the middle of a film.
/// C++: `DlgRecorder::DrawPlaying`.
pub fn choose(world: &mut World, new: &settings::Recorder) {
    let Wishes(old) = world.resource::<Wishes>().clone();
    world.insert_resource(Wishes(new.clone()));
    let Some(film) = world.get_resource::<Film>() else {
        return;
    };
    let (warp, focus) = (film.warp, film.focus.clone());
    if new.replay_warp && !old.replay_warp {
        world.resource_mut::<Clock>().set_warp(warp, 0.0);
    }
    if let Some(name) = focus.filter(|_| new.replay_focus && !old.replay_focus) {
        sit_down(world, &name);
    }
}
// ANCHOR_END: choose

fn ship_named(world: &mut World, name: &str) -> Option<Entity> {
    let mut ships = world.query_filtered::<(Entity, &Name), With<Ship>>();
    let mut ships = ships.iter(world);
    let ship = ships.find(|(_, other)| other.eq_ignore_ascii_case(name));
    ship.map(|(ship, _)| ship)
}

fn body_named(world: &World, name: &str) -> Option<(Entity, Spin)> {
    let bodies = world.get_resource::<Sky>()?.entities().iter();
    let is_it = |body: &&Entity| {
        let other = world.get::<Name>(**body);
        other.is_some_and(|other| other.as_str() == name)
    };
    let body = *bodies.copied().collect::<Vec<_>>().iter().find(is_it)?;
    Some((body, world.get::<Rotation>(body)?.0))
}

/// If the film wants it, the world jumps to a date when a step is over.
pub(crate) fn leap(world: &mut World) {
    let film = world.get_resource_mut::<Film>();
    if let Some(date) = film.and_then(|mut film| film.leap.take()) {
        let moves = Moves {
            orbiting: Way::Ground,
            falling: Way::Ground,
        };
        jump(world, date, moves);
    }
}

/// Whether a film decides how fast the time runs.
pub fn decides_warp(world: &World) -> bool {
    let wishes = world.get_resource::<Wishes>();
    let is_wanted = wishes.is_some_and(|Wishes(wishes)| wishes.replay_warp);
    is_wanted && world.contains_resource::<Film>()
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        SimStep,
        (
            relieve.before(StepPhase::Celestials),
            play.in_set(StepPhase::Composites).after(fly_together),
            tell.after(StepPhase::Publish)
                .after(catch)
                .after(follow)
                .after(collide)
                .after(record)
                .before(Moment::Watch),
        ),
    )
    .add_systems(EndFlight, |mut commands: Commands| {
        commands.remove_resource::<Film>();
    });
}

#[cfg(test)]
mod tests {
    use orbiter_core::ships::{delta_glider, shuttle_pb};
    use orbiter_core::vessel::{Device, Group};

    use super::*;
    use crate::advance;
    use crate::animations::Turn;
    use crate::autopilots::{Autopilot, Program};
    use crate::cues::Look;
    use crate::docking::tests::{before, glider};
    use crate::engines::{hold, put_lever};
    use crate::feet::tests::standing;
    use crate::orders::{Order, obey};
    use crate::pilot::Lever;
    use crate::recorder::{self, Recorder};
    use crate::ships::Course;
    use crate::stack::Stage;
    use crate::stack::tests::shuttle;
    use crate::turning::Attitude;

    /// What somebody does with a ship, and when.
    type Act = (f64, fn(&mut World, Entity));

    /// What can be seen of a ship at a time.
    #[derive(Clone, Debug)]
    struct Seen {
        state: StateVector,
        attitude: Turning,
        look: Look,
        is_landed: bool,
        levers: Vec<f64>,
    }

    fn see(world: &World, ship: Entity) -> Seen {
        let levers = parts_with::<Throttle>(world, ship).into_iter();
        let levers = levers.filter_map(|part| Some(world.get::<Throttle>(part)?.level));
        Seen {
            state: world.get::<Course>(ship).expect("a ship").0,
            attitude: world.get::<Attitude>(ship).expect("a ship").0,
            look: Look::of(world, ship),
            is_landed: world.get::<Landed>(ship).is_some(),
            levers: levers.collect(),
        }
    }

    /// Flies for so many whole seconds, and looks at some ships after each of them.
    fn fly(
        app: &mut App,
        ships: &[Entity],
        seconds: u32,
        steps: u32,
        acts: &[Act],
    ) -> Vec<Vec<Seen>> {
        let mut acts = acts.iter().peekable();
        let watch = (0..seconds).map(|_| {
            for _ in 0..steps {
                let now = app.world().resource::<Clock>().now();
                while let Some((_, act)) = acts.next_if(|(time, _)| *time <= now) {
                    act(app.world_mut(), ships[0]);
                }
                advance(app.world_mut(), f64::from(steps).recip());
            }
            ships.iter().map(|&ship| see(app.world(), ship)).collect()
        });
        watch.collect()
    }

    /// Records a flight, and gives the recording to the same world as it was before.
    fn recorded(
        world: impl Fn() -> (App, Vec<Entity>),
        seconds: u32,
        acts: &[Act],
    ) -> (Vec<Vec<Seen>>, App, Vec<Entity>) {
        let (mut app, ships) = world();
        assert!(recorder::start(app.world_mut()).expect("a scenario"));
        let flight = fly(&mut app, &ships, seconds, 20, acts);
        let (_, recording) = recorder::stop(app.world_mut()).expect("a recording");
        let (mut app, ships) = world();
        show(app.world_mut(), recording, &|_| true);
        (flight, app, ships)
    }

    /// Compares two flights: places to so many meters, attitudes to so many radians.
    fn compare(flight: &[Vec<Seen>], film: &[Vec<Seen>], meters: f64, radians: f64) {
        for (second, (flight, film)) in flight.iter().zip(film).enumerate() {
            for (seen, shown) in flight.iter().zip(film) {
                let away = seen.state.position.distance(shown.state.position);
                assert!(away < meters, "{away} m after {second} s");
                let turn = seen.attitude.attitude.inverse() * shown.attitude.attitude;
                let angle = 2.0 * turn.xyz().length();
                assert!(angle < radians, "{angle} rad after {second} s");
                assert_eq!(seen.look, shown.look, "after {second} s");
                assert_eq!(seen.is_landed, shown.is_landed, "after {second} s");
                for (level, other) in seen.levers.iter().zip(&shown.levers) {
                    assert!((level - other).abs() <= 0.2, "{second}: {level} {other}");
                }
            }
        }
    }

    // ANCHOR: test_again
    #[test]
    fn a_flight_is_shown_again() {
        let glider = || {
            let (app, _, ship) = standing(&delta_glider(false));
            (app, vec![ship])
        };
        let acts: [Act; 8] = [
            (2.0, |world, ship| {
                put_lever(world, ship, Lever::Hover, None, 1.0)
            }),
            (3.0, |world, ship| obey(world, ship, Order::Beacons)),
            (6.0, |world, ship| {
                obey(world, ship, Order::Operate(Device::Gear, Turn::Close));
            }),
            (8.0, |world, ship| {
                put_lever(world, ship, Lever::Main, None, 0.4)
            }),
            (9.0, |world, ship| hold(world, ship, Group::PitchUp, 1.0)),
            (14.0, |world, ship| {
                obey(world, ship, Order::ChangeThrusterMode)
            }),
            (15.0, |world, ship| hold(world, ship, Group::PitchDown, 1.0)),
            (20.0, |world, ship| {
                put_lever(world, ship, Lever::Hover, None, 0.3)
            }),
        ];
        let (flight, mut app, ships) = recorded(glider, 30, &acts);
        // The pictures come at other moments now. Somebody who presses keys during the film
        // changes nothing.
        let keys: [Act; 2] = [
            (5.0, |world, ship| {
                put_lever(world, ship, Lever::Hover, None, 0.0)
            }),
            (5.0, |world, ship| obey(world, ship, Order::Beacons)),
        ];
        let film = fly(&mut app, &ships, 30, 10, &keys);
        compare(&flight, &film, 0.2, 0.02);
    }
    // ANCHOR_END: test_again

    // ANCHOR: test_on
    #[test]
    fn after_the_film_the_ship_flies_on() {
        let world = || {
            let (app, _, ship) = glider();
            (app, vec![ship])
        };
        let acts: [Act; 1] = [(0.0, |world, ship| {
            put_lever(world, ship, Lever::Main, None, 0.5)
        })];
        let (_, mut app, ships) = recorded(world, 10, &acts);
        fly(&mut app, &ships, 9, 20, &[]);
        assert!(is_playing(app.world(), ships[0]));
        let film = fly(&mut app, &ships, 100, 20, &[]);
        assert!(!is_playing(app.world(), ships[0]));
        assert!(app.world().get_resource::<Film>().is_none());

        // The same flight without a camera.
        let (mut app, ships) = world();
        let flight = fly(&mut app, &ships, 109, 20, &acts);
        // Nobody noticed that it was handed over.
        compare(&flight[9..], &film, 0.05, 1e-3);
    }
    // ANCHOR_END: test_on

    #[test]
    fn the_autopilot_knows_the_altitude_that_it_holds() {
        let world = || {
            let (app, _, ship) = standing(&delta_glider(false));
            (app, vec![ship])
        };
        let acts: [Act; 2] = [
            (1.0, |world, ship| {
                put_lever(world, ship, Lever::Hover, None, 1.0)
            }),
            (5.0, |world, ship| {
                obey(world, ship, Order::Autopilot(Program::HoldAltitude));
            }),
        ];
        let held = |app: &App, ship| {
            let autopilot = app.world().get::<Autopilot>(ship);
            autopilot
                .and_then(Autopilot::altitude)
                .expect("an altitude")
        };
        let (_, mut app, ships) = recorded(world, 12, &acts);
        fly(&mut app, &ships, 40, 20, &[]);
        assert!(!is_playing(app.world(), ships[0]));
        let film = held(&app, ships[0]);
        let (mut app, ships) = world();
        fly(&mut app, &ships, 52, 20, &acts);
        let flight = held(&app, ships[0]);
        // The recorder looks after the step, and the ship climbs with less than 20 m/s.
        assert!(
            (film - flight).abs() < 20.0 / 20.0,
            "{film} m, not {flight} m"
        );
    }

    // ANCHOR: test_partners
    #[test]
    fn ships_dock_and_part_again() {
        let world = || {
            let (mut app, _, glider) = glider();
            let error = DVec3::new(0.0, 0.0, 0.5);
            let other = before(&mut app, &shuttle_pb(), glider, error, DVec3::Z * -0.1);
            (app, vec![glider, other])
        };
        let acts: [Act; 1] = [(20.0, |world, ship| obey(world, ship, Order::Undock))];
        let (flight, mut app, ships) = recorded(world, 40, &acts);
        let film = fly(&mut app, &ships, 40, 5, &[]);
        let distance = |seen: &[Seen]| {
            let [one, other] = [&seen[0], &seen[1]].map(|seen| seen.state.position);
            one.distance(other)
        };
        assert!(distance(&film[39]) > distance(&film[15]) + 3.0);
        compare(&flight, &film, 0.05, 1e-3);
    }
    // ANCHOR_END: test_partners

    #[test]
    fn a_shuttle_loses_its_boosters_again() {
        let world = || {
            let (app, ships) = shuttle(Stage::Boosters);
            (app, ships.to_vec())
        };
        let acts: [Act; 2] = [
            (1.0, |world, ship| obey(world, ship, Order::Jettison)),
            (5.0, |world, ship| obey(world, ship, Order::Jettison)),
        ];
        let (flight, mut app, ships) = recorded(world, 10, &acts);
        let film = fly(&mut app, &ships, 10, 20, &[]);
        compare(&flight, &film, 0.5, 0.02);
    }

    #[test]
    fn nobody_records_a_film() {
        let world = || {
            let (app, _, ship) = glider();
            (app, vec![ship])
        };
        let (_, mut app, _) = recorded(world, 2, &[]);
        let world = app.world_mut();
        assert!(!recorder::start(world).expect("a scenario"));
        assert!(world.get_resource::<Recorder>().is_none());
        stop(world);
        assert!(recorder::start(world).expect("a scenario"));
    }

    // ANCHOR: test_notes
    #[test]
    fn a_film_can_have_notes_and_leap_through_time() {
        let world = || {
            let (app, _, ship) = glider();
            (app, vec![ship])
        };
        let (_, mut app, ships) = recorded(world, 10, &[]);
        let events = "NOTEPOS 0.2 0.1 0.8 0.4;NOTE Hello.;NOTEOFF;JUMPTOTIME 5;TACC 10";
        let events = (1..).zip(events.split(';'));
        let events = events.map(|(time, line)| {
            (
                f64::from(time) + 0.5,
                line.parse::<Event>().expect("an event"),
            )
        });
        let clock = app.world().resource::<Clock>().clone();
        let mut film = app.world_mut().resource_mut::<Film>();
        film.set_events(events.collect(), &clock);
        let text = |app: &App| app.world().resource::<Film>().caption.text.clone();
        fly(&mut app, &ships, 3, 20, &[]);
        assert_eq!(text(&app), "Hello.");
        fly(&mut app, &ships, 1, 20, &[]);
        assert_eq!(text(&app), "");
        fly(&mut app, &ships, 1, 20, &[]);
        // From 4.5 to 5 seconds in no time, except for the step in which it happens.
        let clock = app.world().resource::<Clock>();
        assert!((clock.now() - 5.5).abs() < 0.0501, "{}", clock.now());
        assert_eq!(clock.warp(), 1.0);
        fly(&mut app, &ships, 1, 1, &[]);
        assert_eq!(app.world().resource::<Clock>().warp(), 10.0);
    }
    // ANCHOR_END: test_notes
}
