//! The camera: what it follows, and how keys, mouse and trackpad move it.
//!
//! Port of: Src/Orbiter/Camera.cpp, Src/Orbiter/Orbiter.cpp
//!
//! The geometry is in `orbiter_core::camera`.

use std::f64::consts::PI;

use bevy::camera::{Exposure, Hdr};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::ecs::query::QueryData;
use bevy::ecs::system::SystemParam;
use bevy::input::gestures::PinchGesture;
use bevy::input::mouse::{
    AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit,
};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use orbiter_core::camera::{
    Aperture, GroundObserver, Heading, JOURNEY, Lean, Sitter, Stop, Target, TrackMode,
    Tracker, View, journey,
};
use orbiter_core::frames::Place;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::skylight::brightness;
use orbiter_core::sunlight::illuminance;
use orbiter_sim::air::Terrain;
use orbiter_sim::celestials::{Celestial, Orbits, Radius, Rotation};
use orbiter_sim::pilot::Focus;
use orbiter_sim::session::{BeginFlight, FlightResources, OfFlight};
use orbiter_sim::ships::Ship;
use orbiter_sim::turning::Attitude;
use orbiter_sim::vessels::Hull;
use orbiter_sim::{Clock, State};

use crate::air::Daylights;
use crate::input::{Action, Controls, Hat, Keymap};
use crate::models::InSight;
use crate::panels::{Around, Interiors};
use crate::saving::Presets;
use crate::{Eye, frame};

// ANCHOR: observer
/// Who looks at the world: the target, and the way in which the camera follows it.
#[derive(Resource, Clone, Debug, Default)]
pub struct Observer {
    target: Option<Entity>,
    /// How the camera follows.
    pub tie: Tie,
    /// How it follows after the pilot has left the cockpit.
    outside: Tie,
    /// The field of view.
    pub aperture: Aperture,
    departure: Option<Departure>,
}

// ANCHOR: tie
/// What the camera is tied to.
#[derive(Clone, Copy, Debug)]
pub enum Tie {
    /// It flies with its target. Some modes need a second body.
    Track(Tracker, Option<Entity>),
    /// It stands on this body.
    Ground(Entity, GroundObserver),
    /// It sits in its target.
    Cockpit(Sitter),
}
// ANCHOR_END: tie

impl Default for Tie {
    fn default() -> Self {
        Self::Track(Tracker::default(), None)
    }
}

// ANCHOR: departure
/// The view from which the camera is coming.
#[derive(Clone, Copy, Debug)]
struct Departure {
    /// The body that it has left, which goes on moving.
    from: Entity,
    /// The view from there, relative to that body.
    view: View,
    /// The distance from it.
    scale: f64,
    /// The seconds since then.
    elapsed: f64,
}
// ANCHOR_END: departure

impl Observer {
    /// What the camera looks at.
    pub fn target(&self) -> Option<Entity> {
        self.target
    }

    /// Looks at another body at once.
    pub fn jump_to(&mut self, target: Entity) {
        self.target = Some(target);
        self.departure = None;
    }

    /// Travels to another body. C++: `Orbiter::SetView`, `Camera::Drag`.
    pub fn travel_to(&mut self, target: Entity, now: &CurrentView) {
        let Some(from) = self.target.replace(target) else {
            return;
        };
        if from != target {
            self.departure = Some(Departure {
                from,
                view: now.0,
                scale: now.0.position.length(),
                elapsed: 0.0,
            });
        }
        // On the ground of one planet we cannot follow another, nor in a cockpit.
        if let Tie::Ground(..) | Tie::Cockpit(_) = self.tie {
            self.tie = Tie::default();
        }
    }

    /// Takes a view that somebody has put together, at once.
    pub fn settle(&mut self, target: Entity, tie: Tie, aperture: Aperture) {
        self.stand_up();
        self.jump_to(target);
        self.tie = tie;
        self.aperture = aperture;
    }

    // ANCHOR: sit_down
    /// The ship in whose cockpit the camera is.
    pub fn cockpit(&self) -> Option<Entity> {
        self.target.filter(|_| matches!(self.tie, Tie::Cockpit(_)))
    }

    /// Goes into the cockpit of a ship, and looks ahead.
    pub fn sit_down(&mut self, ship: Entity) {
        if self.cockpit().is_none() {
            self.outside = self.tie;
        }
        self.jump_to(ship);
        self.tie = Tie::Cockpit(Sitter::default());
    }

    /// Leaves the cockpit, and looks at the ship as before.
    pub fn stand_up(&mut self) {
        if self.cockpit().is_some() {
            self.tie = self.outside;
        }
    }
    // ANCHOR_END: sit_down
}

/// The view of this frame, relative to the center of the target.
#[derive(Resource, Clone, Copy, Debug)]
pub struct CurrentView(pub View);

impl Default for CurrentView {
    fn default() -> Self {
        Self(View {
            position: DVec3::ZERO,
            attitude: DQuat::IDENTITY,
        })
    }
}
// ANCHOR_END: observer

// ANCHOR: targets
/// What the camera has to know about a planet, a moon or a ship.
#[derive(QueryData)]
struct Sight {
    state: &'static State,
    planet: Option<(&'static Rotation, &'static Radius)>,
    ship: Option<(&'static Attitude, &'static Hull)>,
}

/// Everything that a camera can look at.
#[derive(SystemParam)]
pub(crate) struct Targets<'w, 's> {
    clock: Res<'w, Clock>,
    bodies: Query<'w, 's, Sight>,
    worlds: Query<
        'w,
        's,
        (
            Entity,
            &'static State,
            &'static Rotation,
            &'static Radius,
            Option<&'static Terrain>,
        ),
    >,
}

impl Targets<'_, '_> {
    /// A body as the camera sees it.
    fn get(&self, body: Entity) -> Option<Target> {
        let sight = self.bodies.get(body).ok()?;
        let (attitude, radius) = match (sight.planet, sight.ship) {
            (Some((rotation, radius)), _) => {
                (rotation.0.attitude_at(self.clock.date()), radius.0)
            }
            (None, Some((attitude, hull))) => (attitude.0.attitude, hull.size),
            (None, None) => return None,
        };
        let ground = sight.planet.is_some();
        Some(Target {
            position: sight.state.position,
            attitude,
            radius,
            ground,
        })
    }

    /// How high the ground of a planet is at a place, in meters above the mean radius.
    fn elevation(&self, planet: Entity, place: Place) -> f64 {
        let Ok((.., &Radius(radius), Some(Terrain(relief)))) = self.worlds.get(planet)
        else {
            return 0.0;
        };
        relief.ground(place, place.radius - radius).elevation
    }

    // ANCHOR: lifted
    /// The same position, or one above the ground if a planet is in the way.
    fn lifted(&self, position: DVec3) -> DVec3 {
        /// In meters.
        const LOWEST: f64 = 1.5;
        let near = self.worlds.iter().find_map(|world| {
            let (planet, state, Rotation(spin), &Radius(radius), _) = world;
            let away = position - state.position;
            // No mountain is higher than a hundredth of the radius, except on small
            // moons.
            let is_near = away.length() < radius + (0.01 * radius).max(30e3);
            is_near.then_some((planet, state.position, spin, radius, away))
        });
        let Some((planet, center, spin, radius, away)) = near else {
            return position;
        };
        let attitude = spin.attitude_at(self.clock.date());
        let place = Place::from(attitude.inverse() * away);
        let lowest = radius + self.elevation(planet, place) + LOWEST;
        let lifted = Place {
            radius: place.radius.max(lowest),
            ..place
        };
        center + attitude * DVec3::from(lifted)
    }
    // ANCHOR_END: lifted

    /// The seat of the pilot, if the body is a ship.
    fn seat(&self, body: Entity) -> Option<DVec3> {
        let (_, hull) = self.bodies.get(body).ok()?.ship?;
        Some(hull.seat)
    }
}
// ANCHOR_END: targets

// ANCHOR: tie_to
/// Follows the target in another way, and goes on looking in the same direction. Two modes
/// need a second body. C++: `Orbiter::SetView`, `Camera::SetTrackMode`.
pub fn tie_to(world: &mut World, mode: TrackMode, other: Option<Entity>) {
    fn change(
        In((mode, other)): In<(TrackMode, Option<Entity>)>,
        targets: Targets,
        mut observer: ResMut<Observer>,
    ) {
        observer.stand_up();
        let target = observer.target.and_then(|target| targets.get(target));
        let Some(target) = target else { return };
        let mut tracker = match observer.tie {
            Tie::Track(tracker, _) => tracker,
            Tie::Ground(..) | Tie::Cockpit(_) => Tracker::default(),
        };
        tracker.set_mode(mode, &target);
        observer.tie = Tie::Track(tracker, other);
    }
    // Every world of the program has an observer.
    let _ = world.run_system_cached_with(change, (mode, other));
}
// ANCHOR_END: tie_to

// ANCHOR: leave_wreck
/// If the target is no longer there, the camera goes to the ship that has the pilot
/// now. If there is none, it looks at the body beside it.
fn leave_wreck(
    focus: Res<Focus>,
    eye: Res<Eye>,
    things: Query<(), With<State>>,
    bodies: Query<(Entity, &State), With<Radius>>,
    mut observer: ResMut<Observer>,
) {
    let is_gone = |target| !things.contains(target);
    if !observer.target.is_some_and(is_gone) {
        return;
    }
    if let Some(ship) = focus.0 {
        if observer.cockpit().is_some() {
            observer.sit_down(ship);
        } else {
            observer.jump_to(ship);
        }
        return;
    }
    let away = |state: &State| state.position.distance_squared(eye.0);
    let nearest = bodies
        .iter()
        .min_by(|(_, one), (_, other)| away(one).total_cmp(&away(other)));
    if let Some((body, _)) = nearest {
        observer.stand_up();
        observer.jump_to(body);
    }
}
// ANCHOR_END: leave_wreck

// ANCHOR: follow
/// Moves the eye to the place from which the observer looks, and turns the camera.
fn follow(
    time: Res<Time<Real>>,
    targets: Targets,
    interiors: Interiors,
    mut observer: ResMut<Observer>,
    mut now: ResMut<CurrentView>,
    mut eye: ResMut<Eye>,
    camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
) {
    let Observer {
        target,
        tie,
        aperture,
        departure,
        ..
    } = &mut *observer;
    let seat = target.and_then(|target| match interiors.around(target) {
        Around::Room(_, chair) => Some((chair.eyes, chair.ahead)),
        _ => Some((targets.seat(target)?, Heading::default())),
    });
    let Some(target) = target.and_then(|target| targets.get(target)) else {
        return;
    };
    let place = |body: Entity| Some(targets.get(body)?.position);
    let mut from_ship = None;
    let mut view = match tie {
        Tie::Track(tracker, other) => {
            let view = tracker.follow(&target, other.and_then(place));
            View {
                position: targets.lifted(view.position),
                ..view
            }
        }
        Tie::Ground(planet, observer) => {
            let ground = Place {
                longitude: observer.longitude,
                latitude: observer.latitude,
                radius: 0.0,
            };
            let elevation = targets.elevation(*planet, ground);
            match targets.get(*planet) {
                Some(planet) => observer.view(&planet, elevation, target.position),
                None => return,
            }
        }
        Tie::Cockpit(sitter) => {
            // ANCHOR: from_seat
            sitter.advance(time.delta_secs_f64());
            // As if the ship were at the origin: far away from there, a position is only
            // good to a hundredth of a millimeter.
            let ship = Target {
                position: DVec3::ZERO,
                ..target
            };
            let (eyes, ahead) = seat.unwrap_or_default();
            let view = sitter.view(&ship, eyes, ahead);
            from_ship = Some(view);
            View {
                position: target.position + view.position,
                ..view
            }
            // ANCHOR_END: from_seat
        }
    };

    // On a journey: from the old body, wherever it is now, to the new one.
    let from = departure.and_then(|departure| {
        let origin = place(departure.from)?;
        let position = origin + departure.view.position;
        let view = View {
            position,
            ..departure.view
        };
        Some((view, departure.scale, departure.elapsed / JOURNEY))
    });
    if let Some((start, scale, part)) = from
        && part < 1.0
    {
        let to = Stop {
            view,
            scale: view.position.distance(target.position),
        };
        view = journey(&Stop { view: start, scale }, &to, part);
    } else {
        *departure = None;
    }
    if let Some(departure) = departure {
        departure.elapsed += time.delta_secs_f64();
    }

    eye.0 = view.position;
    now.0 = from_ship.unwrap_or(View {
        position: view.position - target.position,
        ..view
    });
    let (mut transform, mut projection) = camera.into_inner();
    transform.rotation = frame::rotation(view.attitude);
    if let Projection::Perspective(lens) = &mut *projection {
        lens.fov = (2.0 * aperture.half_angle()) as f32;
    }
}
// ANCHOR_END: follow

/// Whether something else than the scene has the mouse.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointerIsTaken {
    /// A window of the program over the scene.
    pub by_window: bool,
    /// The instrument panel.
    pub by_panel: bool,
}

impl PointerIsTaken {
    /// Whether anything has it.
    pub fn is_taken(self) -> bool {
        self.by_window || self.by_panel
    }
}

// ANCHOR: hand
// ANCHOR: gesture
/// What the hands do in this frame, whatever they do it with.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Gesture {
    /// Around the target or of the head: to the right and up, in radians.
    turn: [f64; 2],
    /// Away from the target, as a part of the distance.
    retreat: f64,
}
// ANCHOR_END: gesture

/// The movements of mouse and trackpad.
#[derive(SystemParam)]
struct Pointer<'w, 's> {
    buttons: Res<'w, ButtonInput<MouseButton>>,
    motion: Res<'w, AccumulatedMouseMotion>,
    scroll: Res<'w, AccumulatedMouseScroll>,
    pinches: MessageReader<'w, 's, PinchGesture>,
    taken: Res<'w, PointerIsTaken>,
}

impl Pointer<'_, '_> {
    /// C++: `Camera::UpdateMouse`, `Camera::ProcessMouse`.
    fn gesture(&mut self) -> Gesture {
        // DIVERGES: the original turns only with the right button, because the left one
        // belongs to the switches of a cockpit. Here it belongs to them only where they
        // are.
        let is_drag = self.buttons.pressed(MouseButton::Right)
            || self.buttons.pressed(MouseButton::Left) && !self.taken.by_panel;
        let turn = if is_drag {
            let Vec2 { x, y } = self.motion.delta;
            [x, y].map(|pixels| f64::from(pixels) * -0.005)
        } else {
            [0.0; 2]
        };
        let notches = match self.scroll.unit {
            MouseScrollUnit::Line => self.scroll.delta.y,
            // A trackpad sends pixels, and many of them.
            MouseScrollUnit::Pixel => self.scroll.delta.y / 40.0,
        };
        let pinch: f32 = self.pinches.read().map(|pinch| pinch.0).sum();
        if self.taken.by_window {
            return Gesture::default();
        }
        Gesture {
            turn,
            retreat: -0.12 * f64::from(notches) - 2.0 * f64::from(pinch),
        }
    }
}

// ANCHOR: pace
/// How fast the camera turns while an arrow key is held: the part of the full speed, to
/// the right and up.
#[derive(Default)]
struct Pace([f64; 2]);

impl Pace {
    /// Gets faster, or slower, over most of a second.
    // DIVERGES: the original changes the speed by a fiftieth with every frame, so its
    // camera depends on how fast the computer is.
    fn approach(&mut self, goal: [f64; 2], seconds: f64) -> [f64; 2] {
        let most = seconds / 0.8;
        for (pace, goal) in self.0.iter_mut().zip(goal) {
            *pace += (goal - *pace).clamp(-most, most);
        }
        self.0.map(|pace| pace * seconds)
    }
}
// ANCHOR_END: pace
// ANCHOR_END: hand

// ANCHOR: steer
/// The keyboard, the time for which a key was held, and what is around the pilot.
#[derive(SystemParam)]
struct Keys<'w, 's> {
    controls: Controls<'w>,
    hat: Res<'w, Hat>,
    time: Res<'w, Time<Real>>,
    interiors: Interiors<'w, 's>,
}

/// Moves the camera as the hands want it.
fn steer(
    keys: Keys,
    mut pointer: Pointer,
    targets: Targets,
    now: Res<CurrentView>,
    mut pace: Local<Pace>,
    mut observer: ResMut<Observer>,
) {
    use Action::*;
    let Keys {
        controls,
        hat,
        time,
        interiors,
    } = keys;
    let seconds = time.delta_secs_f64();
    let gesture = pointer.gesture();

    observer.aperture = if controls.asks_for(WidenViewByStep) {
        observer.aperture.step(true)
    } else if controls.asks_for(NarrowViewByStep) {
        observer.aperture.step(false)
    } else {
        let wider = 0.4 * controls.balance([NarrowView, WidenView]) * seconds;
        Aperture::new(observer.aperture.half_angle() * (1.0 + wider))
    };

    let Some(target) = observer.target.and_then(|target| targets.get(target)) else {
        return;
    };
    // On the way there is nothing to steer.
    if observer.departure.is_some() {
        return;
    }
    let around = [
        controls.balance([RotateLeft, RotateRight]),
        controls.balance([RotateDown, RotateUp]),
    ];
    let head = [
        controls.balance([TiltLeft, TiltRight]) + hat.0[0],
        controls.balance([TiltDown, TiltUp]) + hat.0[1],
    ];
    let around_pilot = observer
        .cockpit()
        .map_or(Around::Glass, |ship| interiors.around(ship));
    let retreat = gesture.retreat + controls.balance([Advance, Retreat]) * seconds;
    match &mut observer.tie {
        Tie::Track(tracker, _) => {
            if controls.asks_for(NextTrackMode) {
                tracker.set_mode(tracker.mode().next(), &target);
            }
            // DIVERGES: in the original the arrow keys need `Ctrl` here, which on a Mac
            // changes between desktops.
            let [right, up] = pace.approach(
                [around[0] + head[0], around[1] + head[1]]
                    .map(|key| key.clamp(-1.0, 1.0)),
                seconds,
            );
            let [across, along] = gesture.turn;
            tracker.turn(across + right, along - up, &target);
            if retreat != 0.0 {
                tracker.retreat(retreat, &target);
            }
        }
        Tie::Ground(planet, ground) => {
            /// Meters per second. C++: `CfgCameraPrm.Panspeed`.
            const WALK: f64 = 100.0;
            let Some(planet) = targets.get(*planet) else {
                return;
            };
            let [right, up] = pace.approach(head, seconds);
            let [across, along] = gesture.turn;
            ground.tilt(across - right, along + up);
            let steps = [around[0] * seconds, around[1] * seconds, retreat];
            if steps != [0.0; 3] {
                let view = View {
                    position: target.position + now.0.position,
                    ..now.0
                };
                ground.walk(steps.map(|step| step * WALK), &view, &planet);
            }
        }
        // ANCHOR: look_around
        Tie::Cockpit(sitter) => {
            let looks = [
                controls.balance([LookLeft, LookRight]),
                controls.balance([LookDown, LookUp]),
            ];
            // DIVERGES: in the original the arrow keys always need `Alt` here. We ask for
            // it only where they move an instrument panel without it.
            let head = match around_pilot {
                Around::Panel(_) => [0.0; 2],
                _ => head,
            };
            let keys = [looks[0] + head[0], looks[1] + head[1]];
            let [right, up] =
                pace.approach(keys.map(|key| key.clamp(-1.0, 1.0)), seconds);
            let [across, along] = gesture.turn;
            sitter.turn(across - right, along + up);
            if controls.asks_for(LookAhead) {
                sitter.look(Heading::default());
            }
            // Only in a room there is something to which the pilot can lean.
            if let Around::Room(_, chair) = around_pilot {
                let keys = [LeanForward, LeanLeft, LeanRight].into_iter();
                let mut leans = keys.zip(chair.leans);
                let lean = leans
                    .find_map(|(key, lean)| controls.asks_for(key).then_some(lean));
                let back = controls.asks_for(LeanBack).then_some(Lean::default());
                if let Some(lean) = lean.or(back) {
                    sitter.lean(lean);
                }
            }
        } // ANCHOR_END: look_around
    }
}
// ANCHOR_END: steer

/// Whoever sits inside sees of the outside of the own ship only what is in front of the
/// windows.
fn hide_own_ship(
    observer: Res<Observer>,
    interiors: Interiors,
    mut ships: Query<(Entity, &mut Visibility, Option<&mut InSight>), With<Ship>>,
) {
    let own = observer.cockpit();
    for (ship, mut visibility, in_sight) in &mut ships {
        let meshes = (own == Some(ship)).then(|| match interiors.around(ship) {
            Around::Room(room, _) => room.outside.clone(),
            _ => Vec::new(),
        });
        visibility.set_if_neq(match meshes.as_deref() {
            Some([]) => Visibility::Hidden,
            _ => Visibility::Inherited,
        });
        if let Some(mut in_sight) = in_sight {
            in_sight.set_if_neq(InSight(meshes));
        }
    }
}

/// By how many steps the camera is open more than it would be by itself. A photographer
/// does this for the Moon in an eclipse.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Shutter(pub f64);

// ANCHOR: expose
/// Opens or closes the camera until a white surface that faces the Sun here is just
/// white in the picture.
///
/// In the evening the camera opens as our eyes do: by far not enough to make the night as
/// bright as the day.
fn expose(
    eye: Res<Eye>,
    stars: Query<&State, (With<Celestial>, Without<Orbits>)>,
    daylights: Daylights,
    shutter: Res<Shutter>,
    mut camera: Single<&mut Exposure, With<Camera3d>>,
) {
    /// By how many steps the camera opens when there is only half of the light.
    const ADAPTION: f64 = 0.4;
    /// By how many steps it opens because meadows are darker than paper.
    const GREENER: f64 = 0.5;
    /// The part of the sunlight below which it opens no further.
    const DARKEST: f64 = 1e-4;
    let Some(sun) = stars.iter().next() else {
        return;
    };
    let away = sun.position - eye.0;
    let to_sun = away.normalize_or(DVec3::X);
    let light = daylights.at(eye.0, to_sun);
    let up = light.up.dot(to_sun);
    let here = brightness(light.sky + light.ray * up.max(0.0)).clamp(DARKEST, 1.0);
    // High above the ground there is always some sunlit land or cloud in view. Deep in
    // the air there is more gray and green to see than white.
    let steps = (GREENER - ADAPTION * here.log2()) * light.depth;
    let steps = steps + shutter.0;
    camera.ev100 = exposure_value(illuminance(away.length())) - steps as f32;
}

/// The exposure value with which a white surface in this light, in lux, becomes white.
fn exposure_value(illuminance: f64) -> f32 {
    // White paper sends the light back in all directions: one part in π to the camera.
    let luminance = illuminance / PI;
    // Bevy divides by 1.2 · 2^EV.
    (luminance / 1.2).log2() as f32
}
// ANCHOR_END: expose

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Hdr,
        Projection::Perspective(PerspectiveProjection {
            // In a cockpit, the nearest things are the hands of the pilot. See `room`.
            near: 0.02,
            ..default()
        }),
        Exposure::SUNLIGHT,
        // The colors of the maps are those that we want to see.
        Tonemapping::Linear,
        Bloom::NATURAL,
        IsDefaultUiCamera,
        OfFlight,
    ));
}

/// A camera that people can move, and names that they can click.
pub fn plugin(app: &mut App) {
    let names = (crate::labels::plugin, crate::landmarks::plugin);
    app.add_plugins((names, crate::arrows::plugin))
        .insert_resource(ClearColor(Color::BLACK))
        .init_flight_resource::<Observer>()
        .init_flight_resource::<Shutter>()
        .init_flight_resource::<Presets>()
        .init_flight_resource::<CurrentView>()
        .init_flight_resource::<PointerIsTaken>()
        .init_resource::<Keymap>()
        .init_resource::<Hat>()
        .add_plugins((
            crate::pad::plugin,
            crate::hud::plugin,
            crate::displays::plugin,
            crate::panels::plugin,
        ))
        .add_systems(BeginFlight, spawn_camera)
        .add_systems(Update, steer)
        .add_systems(
            PostUpdate,
            ((leave_wreck, follow, expose).chain(), hide_own_ship).in_set(crate::Look),
        );
}

/// The name of a mode, as the original writes it into the corner of the window.
pub fn describe(mode: TrackMode) -> &'static str {
    match mode {
        TrackMode::TargetRelative => "rel-pos",
        TrackMode::AbsoluteDirection => "abs-dir",
        TrackMode::GlobalFrame => "global frame",
        TrackMode::TargetTo => "target to",
        TrackMode::TargetFrom => "target from",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn white_paper_in_the_sun_is_white() {
        for light in [130_000.0, 144.0] {
            let camera = Exposure {
                ev100: exposure_value(light),
            };
            let paper = light / PI * f64::from(camera.exposure());
            assert!((paper - 1.0).abs() < 1e-5);
        }
        // Photographers know a rule: the exposure value of a sunny day is 15.
        assert!((exposure_value(130_000.0) - 15.0).abs() < 0.1);
    }
}
