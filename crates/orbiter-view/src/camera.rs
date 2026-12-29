//! The camera: what it follows, and how keys, mouse and trackpad move it.
//!
//! Port of: Src/Orbiter/Camera.cpp, Src/Orbiter/Orbiter.cpp
//! Not ported: the camera in a cockpit (Volume 2)
//!
//! The geometry is in `orbiter_core::camera`.

use std::f64::consts::PI;

use bevy::camera::{Exposure, Hdr};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::ecs::system::SystemParam;
use bevy::input::gestures::PinchGesture;
use bevy::input::mouse::{
    AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit,
};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use orbiter_core::camera::{
    Aperture, GroundObserver, JOURNEY, Stop, Target, TrackMode, Tracker, View, journey,
};
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::sunlight::illuminance;
use orbiter_sim::celestials::{Celestial, Orbits, Radius, Rotation};
use orbiter_sim::{Clock, State};

use crate::input::{Action, Controls, Keymap};
use crate::{Eye, frame};

// ANCHOR: observer
/// Who looks at the world: the target, and the way in which the camera follows it.
#[derive(Resource, Clone, Debug, Default)]
pub struct Observer {
    target: Option<Entity>,
    /// How the camera follows.
    pub tie: Tie,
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
        // On the ground of one planet we cannot follow another.
        if let Tie::Ground(..) = self.tie {
            self.tie = Tie::default();
        }
    }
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
/// Everything that a camera can look at.
#[derive(SystemParam)]
pub(crate) struct Targets<'w, 's> {
    clock: Res<'w, Clock>,
    bodies: Query<
        'w,
        's,
        (
            &'static State,
            Option<&'static Rotation>,
            Option<&'static Radius>,
        ),
    >,
}

impl Targets<'_, '_> {
    /// A body as the camera sees it.
    fn get(&self, body: Entity) -> Option<Target> {
        /// The size of a ship, as long as we know nothing about its class.
        const SHIP: f64 = 10.0;
        let (state, rotation, radius) = self.bodies.get(body).ok()?;
        let attitude = rotation.map(|spin| spin.0.attitude_at(self.clock.date()));
        Some(Target {
            position: state.position,
            attitude: attitude.unwrap_or(DQuat::IDENTITY),
            radius: radius.map_or(SHIP, |radius| radius.0),
            ground: radius.is_some(),
        })
    }
}
// ANCHOR_END: targets

// ANCHOR: follow
/// Moves the eye to the place from which the observer looks, and turns the camera.
fn follow(
    time: Res<Time<Real>>,
    targets: Targets,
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
    } = &mut *observer;
    let Some(target) = target.and_then(|target| targets.get(target)) else {
        return;
    };
    let place = |body: Entity| Some(targets.get(body)?.position);
    let mut view = match tie {
        Tie::Track(tracker, other) => tracker.follow(&target, other.and_then(place)),
        Tie::Ground(planet, observer) => match targets.get(*planet) {
            Some(planet) => observer.view(&planet, target.position),
            None => return,
        },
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
    now.0 = View {
        position: view.position - target.position,
        ..view
    };
    let (mut transform, mut projection) = camera.into_inner();
    transform.rotation = frame::rotation(view.attitude);
    if let Projection::Perspective(lens) = &mut *projection {
        lens.fov = (2.0 * aperture.half_angle()) as f32;
    }
}
// ANCHOR_END: follow

/// Whether something else, such as a window over the scene, has the mouse.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointerIsTaken(pub bool);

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
        // belongs to the switches of a cockpit. Outside there are none.
        let drags = [MouseButton::Left, MouseButton::Right];
        let turn = if self.buttons.any_pressed(drags) {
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
        if self.taken.0 {
            return Gesture::default();
        }
        Gesture {
            turn,
            retreat: -0.12 * f64::from(notches) - 2.0 * f64::from(pinch),
        }
    }
}

// ANCHOR: pace
/// How fast the camera turns while an arrow key is held: the part of the full speed, to the
/// right and up.
#[derive(Default)]
struct Pace([f64; 2]);

impl Pace {
    /// Gets faster, or slower, over most of a second.
    // DIVERGES: the original changes the speed by a fiftieth with every frame, so its camera
    // depends on how fast the computer is.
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
/// Moves the camera as the hands want it.
fn steer(
    controls: Controls,
    time: Res<Time<Real>>,
    mut pointer: Pointer,
    targets: Targets,
    now: Res<CurrentView>,
    mut pace: Local<Pace>,
    mut observer: ResMut<Observer>,
) {
    use Action::*;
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
        controls.balance([TiltLeft, TiltRight]),
        controls.balance([TiltDown, TiltUp]),
    ];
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
    }
}
// ANCHOR_END: steer

// ANCHOR: expose
/// Opens or closes the camera until a white surface that faces the Sun here is just white in
/// the picture.
fn expose(
    eye: Res<Eye>,
    stars: Query<&State, (With<Celestial>, Without<Orbits>)>,
    mut camera: Single<&mut Exposure, With<Camera3d>>,
) {
    if let Some(sun) = stars.iter().next() {
        camera.ev100 = exposure_value(illuminance(sun.position.distance(eye.0)));
    }
}

/// The exposure value with which a white surface in this light, in lux, becomes white.
fn exposure_value(illuminance: f64) -> f32 {
    // White paper sends the light back in all directions, and to the camera one part in π.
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
            near: 1.0,
            ..default()
        }),
        Exposure::SUNLIGHT,
        // The colors of the maps are those that we want to see.
        Tonemapping::Linear,
        Bloom::NATURAL,
    ));
}

/// A camera that people can move, and names that they can click.
pub fn plugin(app: &mut App) {
    app.add_plugins(crate::labels::plugin)
        .insert_resource(ClearColor(Color::BLACK))
        .init_resource::<Observer>()
        .init_resource::<CurrentView>()
        .init_resource::<PointerIsTaken>()
        .init_resource::<Keymap>()
        .add_systems(Startup, spawn_camera)
        .add_systems(Update, steer)
        .add_systems(PostUpdate, (follow, expose).chain().in_set(crate::Look));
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
