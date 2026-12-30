//! What the pilot hears: the way of every sound from its ship to the ear.
//!
//! Port of: Sound/XRSound/src/VesselXRSoundEngine.cpp, Sound/XRSound/src/XRSoundEngine.cpp

mod cabin;
mod library;
mod speaker;
mod tape;

use std::collections::BTreeMap;

use bevy::ecs::query::QueryData;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use orbiter_core::glam::DVec3;
use orbiter_core::settings;
use orbiter_core::sound::{Fading, Puff, Reach, Sound, Trail, boom, carried};
use orbiter_sim::air::{Envelope, Nearby};
use orbiter_sim::celestials::{Orbits, Rotation};
use orbiter_sim::composites::FliesWith;
use orbiter_sim::loading::VesselClass;
use orbiter_sim::noises::{Noise, NoisePlugin, Noises, Recordings};
use orbiter_sim::pilot::Focus;
use orbiter_sim::session::FlightResources;
use orbiter_sim::{Clock, State};

pub use self::speaker::Loudspeaker;
use crate::camera::Observer;
use crate::{Eye, Look};

/// Lets the pilot hear the ships.
pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(NoisePlugin)
            .init_resource::<Mixer>()
            .init_flight_resource::<Ears>()
            .init_flight_resource::<Score>()
            .add_plugins((cabin::plugin, speaker::plugin))
            .add_systems(PostUpdate, hear.in_set(Hear));
        app.configure_sets(PostUpdate, (Hear, Play).chain().after(Look));
    }
}

/// The systems that decide what there is to hear.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Hear;

/// The systems that play it.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Play;

// ANCHOR: score
/// What the program shall play while a picture is on the screen.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Score {
    /// Everything that lasts. What is no longer here stops.
    pub lasting: BTreeMap<Voice, Tone>,
    /// What begins now and ends alone.
    pub once: Vec<(Voice, Tone)>,
    /// Whether the ear is in a cabin.
    pub is_inside: bool,
}

/// Who makes a sound, and which one. Music has no ship.
pub type Voice = (Option<Entity>, Sound);

/// How a sound arrives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    /// Its volume, from 0 to 1.
    pub volume: f64,
    /// By how much its pitch is higher or lower.
    pub pitch: f64,
}

impl Tone {
    /// A sound as it is.
    fn plain(volume: f64) -> Self {
        Self { volume, pitch: 1.0 }
    }
}
// ANCHOR_END: score

/// What the pilot wants to hear.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Mixer {
    /// The sliders and switches.
    pub settings: settings::Sound,
    /// Whether everything waits.
    pub is_paused: bool,
    /// If the pictures become a video, the time between two of them, in seconds.
    pub step: Option<f64>,
}

impl Mixer {
    /// The time that passes for the pilot while a picture is on the screen, in seconds.
    fn seconds(&self, time: &Time<Real>) -> f64 {
        self.step.unwrap_or_else(|| time.delta_secs_f64())
    }
}

/// A ship that can be heard.
#[derive(QueryData)]
struct Heard {
    ship: Entity,
    state: &'static State,
    orbits: &'static Orbits,
    nearby: &'static Nearby,
    noises: &'static Noises,
    class: Option<&'static VesselClass>,
}

/// Somebody who listens, and the world around.
#[derive(SystemParam)]
struct Listener<'w, 's> {
    clock: Res<'w, Clock>,
    observer: Res<'w, Observer>,
    eye: Res<'w, Eye>,
    focus: Res<'w, Focus>,
    mixer: Res<'w, Mixer>,
    recordings: Res<'w, Recordings>,
    bodies:
        Query<'w, 's, (&'static State, &'static Rotation, Option<&'static Envelope>)>,
    rides: Query<'w, 's, &'static FliesWith>,
}

/// Below this pressure a ship is in space, in pascals.
/// C++: `VesselXRSoundEngine::InAtmosphere`.
const SPACE: f64 = 0.1;

// ANCHOR: scene
/// A ship and the ear, in axes that turn with the planet and its air.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Scene {
    ship: DVec3,
    ear: DVec3,
    /// The air around the ship, if there is any.
    air: Option<Medium>,
}

/// What carries the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Medium {
    /// In pascals.
    pressure: f64,
    /// How fast the sound is, in m/s.
    speed: f64,
}

impl Listener<'_, '_> {
    /// Where a ship and the ear are.
    fn scene(&self, ship: &HeardItem) -> Option<Scene> {
        let (center, rotation, envelope) = self.bodies.get(ship.orbits.0).ok()?;
        let axes = rotation.0.attitude_at(self.clock.date()).inverse();
        let [ship_place, ear] = [ship.state.position, self.eye.0]
            .map(|place| axes * (place - center.position));
        let air = ship.nearby.0.and_then(|nearby| nearby.air);
        let air = air.zip(envelope).map(|(air, Envelope(all))| Medium {
            pressure: air.pressure,
            speed: all.speed_of_sound(&air),
        });
        Some(Scene {
            ship: ship_place,
            ear,
            air: air.filter(|air| air.pressure > SPACE),
        })
    }

    /// The ship that leads a group of docked ships.
    fn lead_of(&self, ship: Entity) -> Entity {
        self.rides.get(ship).map_or(ship, |ride| ride.lead)
    }
}
// ANCHOR_END: scene

/// What is on its way from every ship to the ear.
#[derive(Resource, Debug, Default)]
struct Ears {
    /// The time of the last picture.
    before: f64,
    ways: BTreeMap<Entity, Way>,
}

// ANCHOR: hear
/// Listens to all ships while a picture is made.
/// C++: `VesselXRSoundEngine::UpdateSoundState`.
fn hear(
    listener: Listener,
    ships: Query<Heard>,
    mut news: MessageReader<Noise>,
    mut ears: ResMut<Ears>,
    mut score: ResMut<Score>,
) {
    score.once.clear();
    let now = listener.clock.now();
    let seconds = now - std::mem::replace(&mut ears.before, now);
    if seconds == 0.0 {
        // The world stands still, and so does everything that one hears.
        return;
    }
    let news: Vec<_> = news.read().collect();
    let cockpit = listener.observer.cockpit();
    let cabin = cockpit.map(|ship| listener.lead_of(ship));
    score.lasting.clear();
    score.is_inside = cockpit.is_some();
    ears.ways.retain(|&ship, _| ships.contains(ship));
    for ship in &ships {
        let own = Position {
            is_in_cabin: cockpit == Some(ship.ship),
            // The hull carries the sounds of ships that are docked, too.
            // DIVERGES: in the original one hears them as if they were somewhere else.
            is_joined: cabin == Some(listener.lead_of(ship.ship)),
            has_focus: listener.focus.0 == Some(ship.ship),
        };
        let class = ship.class.map_or("", |class| &class.0);
        let book = listener.recordings.0.book(class);
        let happened = news.iter().filter(|noise| noise.ship == ship.ship);
        let happened = happened.flat_map(|noise| {
            // If sound needs no time, nobody can overtake it, and there is a bang as in the
            // original: whenever the ship is just as fast as it.
            let is_limit = matches!(noise.sound, Sound::Mach(1) | Sound::Subsonic);
            let bang = is_limit && !listener.mixer.settings.takes_time;
            let bang = bang.then_some((Sound::Boom, noise.volume));
            [Some((noise.sound, noise.volume)), bang]
        });
        let happened = happened.flatten();
        let mut far = Both::default();
        let once = happened.map(|noise| (true, noise));
        let lasting = ship.noises.lasting.iter().map(|&noise| (false, noise));
        for (is_once, (sound, volume)) in lasting.chain(once) {
            let voice = (Some(ship.ship), sound);
            match own.path(book.reach(sound)) {
                Path::Hull if is_once => score.once.push((voice, Tone::plain(volume))),
                Path::Hull => {
                    score.lasting.insert(voice, Tone::plain(volume));
                }
                Path::Air(full) => {
                    let list = if is_once {
                        &mut far.once
                    } else {
                        &mut far.lasting
                    };
                    list.push(Loud {
                        sound,
                        volume,
                        full,
                    });
                }
                Path::Nothing => {}
            }
        }
        let Some(scene) = listener.scene(&ship) else {
            continue;
        };
        let way = ears.ways.entry(ship.ship).or_default();
        let arrived = way.carry(now, seconds, &scene, far, &listener.mixer.settings);
        if own.is_joined {
            // Whoever is in the ship hears nothing of the noise that it has left behind.
            continue;
        }
        let name = |(sound, tone)| ((Some(ship.ship), sound), tone);
        score.lasting.extend(arrived.lasting.into_iter().map(name));
        score.once.extend(arrived.once.into_iter().map(name));
    }
}
// ANCHOR_END: hear

// ANCHOR: path
/// Where the ear is, seen from a ship.
#[derive(Clone, Copy, Debug)]
struct Position {
    is_in_cabin: bool,
    /// Whether it is in this ship, or in one that is docked to it.
    is_joined: bool,
    has_focus: bool,
}

/// How a sound comes to the ear.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Path {
    /// Through the ship or a wire, at once and without a loss.
    Hull,
    /// Through the air. Up to so many meters nothing gets lost.
    Air(f64),
    /// Not at all.
    Nothing,
}

impl Position {
    fn path(self, reach: Reach) -> Path {
        let hull_if = |is_heard| if is_heard { Path::Hull } else { Path::Nothing };
        match (reach, reach.full()) {
            (_, Some(_)) if self.is_joined => Path::Hull,
            (_, Some(full)) => Path::Air(full),
            (Reach::Cabin, _) => hull_if(self.is_in_cabin),
            (Reach::Wind, _) => hull_if(self.has_focus && !self.is_in_cabin),
            // A radio is with the pilot, wherever the camera is.
            _ => hull_if(self.has_focus),
        }
    }
}
// ANCHOR_END: path

/// A sound that goes through the air.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Loud {
    sound: Sound,
    /// Its volume near the ship, from 0 to 1.
    volume: f64,
    /// Up to this distance nothing gets lost, in meters.
    full: f64,
}

impl Loud {
    /// What is left of it at a distance, if that is anything.
    fn arrive(
        &self,
        fading: Fading,
        distance: f64,
        pitch: f64,
    ) -> Option<(Sound, Tone)> {
        let volume = self.volume * fading.at(distance, self.full);
        (volume > 0.0).then_some((self.sound, Tone { volume, pitch }))
    }
}

/// Sounds that begin and sounds that go on.
#[derive(Clone, Debug, PartialEq)]
struct Both<T> {
    lasting: Vec<T>,
    once: Vec<T>,
}

impl<T> Default for Both<T> {
    fn default() -> Self {
        Self {
            lasting: Vec::new(),
            once: Vec::new(),
        }
    }
}

// ANCHOR: way
/// The way from a ship to the ear, and what is on it.
#[derive(Debug, Default)]
struct Way {
    /// What lasts.
    trail: Trail<Cloud>,
    /// What happens once. Nothing of it gets lost, even if two things arrive together.
    events: Vec<Puff<Loud>>,
    /// Where the ship and the ear were while the last picture was made.
    before: Option<[DVec3; 2]>,
}

/// Everything that lasts at one moment.
#[derive(Clone, Debug, Default, PartialEq)]
struct Cloud {
    sounds: Vec<Loud>,
    /// The part of the volume that the air carries.
    part: f64,
}

impl Way {
    /// Sends the sounds of a ship on their way, and tells what arrives after some seconds.
    fn carry(
        &mut self,
        now: f64,
        seconds: f64,
        scene: &Scene,
        mut sent: Both<Loud>,
        settings: &settings::Sound,
    ) -> Both<(Sound, Tone)> {
        let &Scene { ship, ear, air } = scene;
        let before = self.before.replace([ship, ear]).unwrap_or([ship, ear]);
        let [ship_speed, ear_speed] = [(ship, before[0]), (ear, before[1])]
            .map(|(now, before)| (now - before) / seconds);
        let fading = settings.fading;
        let part = match air {
            Some(air) => carried(air.pressure),
            None => f64::from(!settings.silent_space),
        };
        for loud in sent.lasting.iter_mut().chain(&mut sent.once) {
            loud.volume *= part;
        }
        let Some(air) = air.filter(|_| settings.takes_time) else {
            // Everything arrives at once: as in the original, or in a space that somebody
            // does not want to be silent.
            self.trail.clear();
            self.events.clear();
            let distance = ear.distance(ship);
            let [lasting, once] = [sent.lasting, sent.once].map(|sounds| {
                let sounds = sounds.iter();
                let arrived = sounds.filter_map(|it| it.arrive(fading, distance, 1.0));
                arrived.collect()
            });
            return Both { lasting, once };
        };

        let puff = Puff {
            time: now,
            position: ship,
            velocity: ship_speed,
            speed: air.speed,
            content: (),
        };
        let once = sent.once.into_iter();
        self.events.extend(once.map(|loud| puff.with(loud)));
        // A silent ship needs only one puff, which says that it is silent.
        let was_loud = |last: &Puff<Cloud>| !last.content.sounds.is_empty();
        let sounds = sent.lasting;
        if !sounds.is_empty() || self.trail.last().is_some_and(was_loud) {
            self.trail.send(puff.with(Cloud { sounds, part }));
        }

        let mut arrived = Both::default();
        if let Some(heard) = self.trail.hear(now, ear, ear_speed) {
            let Cloud { sounds, part } = &heard.puff.content;
            let sounds = sounds.iter();
            arrived.lasting = sounds
                .filter_map(|it| it.arrive(fading, heard.distance, heard.pitch))
                .collect();
            if heard.is_boom {
                let volume = part * boom(heard.distance);
                arrived.once.push((Sound::Boom, Tone::plain(volume)));
            }
        }
        self.events
            .retain(|event| now - event.time < Trail::<Cloud>::LONGEST);
        let events = self.events.extract_if(.., |it| it.has_arrived(now, ear));
        arrived.once.extend(events.filter_map(|event| {
            let heard = event.heard_at(ear, ear_speed);
            event.content.arrive(fading, heard.distance, heard.pitch)
        }));
        arrived
    }
}
// ANCHOR_END: way

#[cfg(test)]
mod tests {
    use super::*;

    /// Air as at the ground of the Earth.
    const AIR: Option<Medium> = Some(Medium {
        pressure: 101_325.0,
        speed: 340.0,
    });
    const PICTURE: f64 = 0.05;

    const ENGINE: Loud = Loud {
        sound: Sound::MainEngines,
        volume: 1.0,
        full: 125.0,
    };

    /// Lets a ship fly past somebody who stands still, and tells for every picture what
    /// they hear. `place` is where the ship is at a time, and `sent` what it sends
    /// then.
    fn listen(
        seconds: f64,
        air: Option<Medium>,
        settings: &settings::Sound,
        place: impl Fn(f64) -> DVec3,
        sent: impl Fn(f64) -> Both<Loud>,
    ) -> Vec<(f64, Both<(Sound, Tone)>)> {
        let mut way = Way::default();
        let pictures = 1..=(seconds / PICTURE).round() as usize;
        let heard = pictures.map(|number| {
            let now = number as f64 * PICTURE;
            let scene = Scene {
                ship: place(now),
                ear: DVec3::ZERO,
                air,
            };
            (now, way.carry(now, PICTURE, &scene, sent(now), settings))
        });
        heard.collect()
    }

    fn lasting(loud: Loud) -> Both<Loud> {
        Both {
            lasting: vec![loud],
            once: vec![],
        }
    }

    // ANCHOR: test_launch
    #[test]
    fn a_launch_is_heard_when_its_sound_arrives() {
        // The engine works for ten seconds, five kilometers away.
        let place = |_| DVec3::X * 5000.0;
        let engine = |now: f64| {
            if now <= 10.0 {
                lasting(ENGINE)
            } else {
                Both::default()
            }
        };
        let settings = settings::Sound::default();
        let heard = listen(40.0, AIR, &settings, place, engine);
        let loud = heard.iter().filter(|(_, heard)| !heard.lasting.is_empty());
        let loud: Vec<_> = loud.collect();
        let [(first, sounds), .., (last, _)] = loud[..] else {
            panic!("nobody has heard anything");
        };
        // 5000 / 340 seconds, and the first puff leaves with the first picture.
        assert!((first - 14.76).abs() < 0.05, "{first}");
        assert!((last - first - 10.0).abs() < 0.1, "{last}");
        let (sound, Tone { volume, pitch }) = sounds.lasting[0];
        assert_eq!((sound, pitch), (Sound::MainEngines, 1.0));
        assert_eq!(volume, 125.0 / 5000.0);

        // As in the original: at once, and at this distance nothing.
        let original = settings::Sound {
            takes_time: false,
            fading: Fading::Square,
            ..settings
        };
        let heard = listen(40.0, AIR, &original, place, engine);
        assert!(heard.iter().all(|(_, heard)| heard.lasting.is_empty()));
        let near = |_| DVec3::X * 250.0;
        let heard = listen(1.0, AIR, &original, near, engine);
        assert_eq!(
            heard[0].1.lasting,
            [(Sound::MainEngines, Tone::plain(0.25))]
        );
    }
    // ANCHOR_END: test_launch

    // ANCHOR: test_boom
    #[test]
    fn only_the_boom_of_a_fast_ship_comes_before_its_noise() {
        // At 680 m/s and ten kilometers high, away from us after ten seconds.
        let place = |now: f64| DVec3::new(680.0 * (now - 10.0), 10e3, 0.0);
        let settings = settings::Sound::default();
        let heard = listen(60.0, AIR, &settings, place, |_| lasting(ENGINE));
        let first = heard.iter().find(|(_, heard)| *heard != Both::default());
        let Some((time, Both { lasting, once })) = first else {
            panic!("nobody has heard anything");
        };
        // The cone has an angle of 30 degrees, so the ship is √3 times as far as it is
        // high.
        assert!(
            (time - 10.0 - 3.0_f64.sqrt() * 10e3 / 680.0).abs() < 0.1,
            "{time}"
        );
        let [(Sound::Boom, boom)] = once[..] else {
            panic!("{once:?}");
        };
        // It has come 10 km / cos 30° far.
        assert!((boom.volume - (2.0 / 11.55_f64).powf(0.75)).abs() < 0.01);
        let (_, engine) = lasting[0];
        assert!(boom.volume > 20.0 * engine.volume);
        let booms = heard.iter().flat_map(|(_, heard)| &heard.once);
        assert_eq!(booms.count(), 1);
    }
    // ANCHOR_END: test_boom

    #[test]
    fn space_is_silent_unless_somebody_wants_to_hear_it() {
        let place = |_| DVec3::X * 250.0;
        for (silent_space, volume) in [(true, None), (false, Some(0.5))] {
            let settings = settings::Sound {
                silent_space,
                ..default()
            };
            let heard = listen(PICTURE, None, &settings, place, |_| lasting(ENGINE));
            let engine = heard[0].1.lasting.first();
            assert_eq!(engine.map(|(_, tone)| tone.volume), volume);
        }
    }

    #[test]
    fn two_things_at_once_are_both_heard() {
        // The ship comes so fast that several pictures arrive together.
        let place = |now: f64| DVec3::X * (3400.0 - 300.0 * now);
        let valve = |number| Loud {
            sound: Sound::Valve(number, true),
            volume: 1.0,
            full: 1000.0,
        };
        let sent = |now: f64| {
            let number = (now / PICTURE).round() as usize;
            Both {
                lasting: vec![],
                once: (number <= 20).then(|| valve(number)).into_iter().collect(),
            }
        };
        let settings = settings::Sound::default();
        let heard = listen(12.0, AIR, &settings, place, sent);
        let valves = heard.iter().flat_map(|(_, heard)| &heard.once);
        let valves: Vec<_> = valves.map(|&(sound, _)| sound).collect();
        let all: Vec<_> = (1..=20).map(|it| Sound::Valve(it, true)).collect();
        assert_eq!(valves, all);
        // They have left the ship in a second, and need an eighth of it to arrive.
        let times = heard.iter().filter(|(_, heard)| !heard.once.is_empty());
        assert!(times.count() <= 5);
    }

    #[test]
    fn who_hears_what() {
        let far = Reach::Far;
        let all = [far, Reach::Cabin, Reach::Radio, Reach::Wind];
        let paths = |is_in_cabin, is_joined, has_focus| {
            let position = Position {
                is_in_cabin,
                is_joined,
                has_focus,
            };
            all.map(|reach| position.path(reach))
        };
        use Path::*;
        let pilot = paths(true, true, true);
        assert_eq!(pilot, [Hull, Hull, Hull, Nothing]);
        let docked = paths(false, true, false);
        assert_eq!(docked, [Hull, Nothing, Nothing, Nothing]);
        let outside = paths(false, false, true);
        assert_eq!(outside, [Air(125.0), Nothing, Hull, Hull]);
        let stranger = paths(false, false, false);
        assert_eq!(stranger, [Air(125.0), Nothing, Nothing, Nothing]);
    }
}
