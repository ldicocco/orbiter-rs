//! The solar sail: a mirror as large as a village, which sunlight pushes.
//!
//! Port of: Src/Vessel/Solarsail/Solarsail.cpp, Src/Vessel/Solarsail/SolarSail.h
//! Not ported: the sail that billows
//!
//! In the original only a script can move the four paddles at the ends of the masts. Here
//! they follow the stick until a script takes them.

use std::f64::consts::{FRAC_PI_2, PI};

use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use orbiter_core::aerodynamics::Airframe;
use orbiter_core::animation::{Animation, Animations, Motion, MovingPart};
use orbiter_core::config::Mistake;
use orbiter_core::contact::{Foot, Gear};
use orbiter_core::glam::{DMat3, DQuat, DVec3};
use orbiter_core::radiation::on_mirror;
use orbiter_core::scenario::Notes;
use orbiter_core::vessel::{Design, Port};
use orbiter_sim::animations::AnimationStates;
use orbiter_sim::celestials::Mass;
use orbiter_sim::displays::Displays;
use orbiter_sim::ground::Landed;
use orbiter_sim::modules::{AddShips, Deed, LongestStep, Module, Moment, Words};
use orbiter_sim::pilot::Pilot;
use orbiter_sim::radiation::{Sail, Sunshine};
use orbiter_sim::turning::{Attitude, Push, Rigid};
use orbiter_sim::{Clock, SimStep};

use crate::sail_mode::SailMode;

// ANCHOR: numbers
/// The radius of the sail, in meters. C++: `SAIL_RADIUS`.
pub const RADIUS: f64 = 500.0;
/// The area of one paddle, in m². C++: `paddle_area`.
const PADDLE: f64 = 7812.5;
/// How far the paddles are from the center, in meters. C++: `ppos`.
const ARM: f64 = 550.0;
/// The masts with the paddles at their ends: below, on the left, above, on the right.
const MASTS: [DVec3; 4] = [
    DVec3::new(0.0, -ARM, 0.0),
    DVec3::new(-ARM, 0.0, 0.0),
    DVec3::new(0.0, ARM, 0.0),
    DVec3::new(ARM, 0.0, 0.0),
];
/// The tilt at which the light pushes a mirror sideways as much as it can, in radians: the
/// square of its sine is 1/3.
pub const BEST_TILT: f64 = 0.615_479_708_670_387_3;
// ANCHOR_END: numbers

// ANCHOR: design
/// What the ship is made of. C++: `SolarSail::clbkSetClassCaps`, `DefineAnimations`.
pub fn design() -> Design {
    // Every paddle turns around its own mast, by half a turn in all. In the middle it is
    // parallel to the sail.
    // DIVERGES: in the original the pictures of the paddles turn the other way, and light
    // pushes them as if they were tilted to the other side. Its forces are right.
    let paddle = |number: usize| MovingPart {
        animation: number,
        during: [0.0, 1.0],
        mesh: 0,
        groups: vec![4 + number],
        motion: Motion::Turn {
            hinge: DVec3::ZERO,
            axis: MASTS[number].abs().normalize(),
            angle: -PI,
        },
        parent: None,
    };
    let level = Animation {
        drawn: 0.5,
        start: 0.5,
        word: None,
    };
    let feet = [[0.0, -1.5, 2.0], [-1.0, -1.5, -1.5], [1.0, -1.5, -1.5]];
    Design {
        size: 2.0 * RADIUS,
        empty_mass: 100.0,
        inertia: Some(DVec3::new(3e3, 3e3, 6e3)),
        ports: vec![Port {
            place: DVec3::new(0.0, 1.3, -1.0),
            direction: DVec3::Y,
            up: -DVec3::Z,
            channel: None,
        }],
        meshes: vec![("SolarSail".to_owned(), DVec3::ZERO)],
        animations: Animations {
            list: vec![level; MASTS.len()],
            parts: (0..MASTS.len()).map(paddle).collect(),
        },
        airframe: Airframe {
            cross_sections: DVec3::new(10.5, 15.0, 5.8),
            turning_drag: DVec3::new(0.6, 0.6, 0.35),
            blunt: Some(DVec3::new(0.6, 0.9, 0.3)),
            ..Airframe::default()
        },
        gear: Gear::new(feet.map(|foot| Foot::usual(foot.into())), &[]),
        camera: DVec3::new(0.0, 0.8, 0.0),
        ..Design::default()
    }
}
// ANCHOR_END: design

// ANCHOR: rig
/// A ship with four paddles that follow the stick.
#[derive(Component, Clone, Copy, Debug, Default)]
#[require(Sail, LongestStep(10.0), Words(WORDS))]
pub struct Paddles {
    /// Whether a script has moved them. They stay there until the next touch of the stick.
    is_held: bool,
}

fn rig(ship: &mut EntityWorldMut, _notes: &Notes) -> Result<(), Mistake> {
    ship.insert(Paddles::default());
    Ok(())
}

/// Adds the ship, the systems that make it fly, and its instrument.
pub fn plugin(app: &mut App) {
    app.add_ship(Module {
        design: Some(|_| Ok(design())),
        rig,
        ..Module::new("SolarSail")
    })
    .add_systems(
        SimStep,
        (steer.in_set(Moment::Steer), push.in_set(Moment::Push)),
    );
    let mut displays = app.world_mut().resource_mut::<Displays>();
    displays.offer::<SailMode>();
}
// ANCHOR_END: rig

// ANCHOR: push
/// The way that a paddle points after it has turned by an angle around its mast.
fn normal(mast: DVec3, angle: f64) -> DVec3 {
    DQuat::from_axis_angle(-mast.abs().normalize(), angle) * DVec3::Z
}

/// The force of the light on a paddle at the end of a mast, and its torque around the
/// center of the sail. C++: `SolarSail::clbkPreStep`.
fn on_paddle(light: DVec3, mast: DVec3, angle: f64) -> (DVec3, DVec3) {
    let force = on_mirror(light, normal(mast, angle), PADDLE);
    (force, force.cross(mast))
}

/// The force and the torque of the light on the sail with its paddles at these angles.
/// C++: `SolarSail::clbkGetRadiationForce`.
pub fn load(light: DVec3, angles: [f64; 4]) -> (DVec3, DVec3) {
    let sail = on_mirror(light, DVec3::Z, PI * RADIUS.powi(2));
    let paddles = MASTS.into_iter().zip(angles);
    paddles.fold((sail, DVec3::ZERO), |(force, torque), (mast, angle)| {
        let (push, turn) = on_paddle(light, mast, angle);
        (force + push, torque + turn)
    })
}

/// The angles of the paddles, in radians from the middle.
pub fn angles(states: &AnimationStates) -> [f64; 4] {
    let mut states = states.0.iter().map(|paddle| (paddle.state - 0.5) * PI);
    std::array::from_fn(|_| states.next().unwrap_or(0.0))
}

/// A sail that does not stand on the ground.
type Free = (With<Paddles>, Without<Landed>);

/// Lets the light push.
fn push(mut sails: Query<(&Sunshine, &AnimationStates, &mut Push), Free>) {
    for (light, states, mut push) in &mut sails {
        let (force, torque) = load(light.0, angles(states));
        push.force += force;
        push.torque += torque;
    }
}
// ANCHOR_END: push

// ANCHOR: aim
/// The angles of the paddles for which the light turns the sail with this torque.
///
/// Four angles make three torques, and none of the relations is a straight line. So this
/// begins with a guess, looks what a small change of each paddle does, and goes where the
/// torque should be. Then it looks again from there.
fn aim(light: DVec3, wish: DVec3) -> [f64; 4] {
    /// Four blades of a windmill, 20° askew, two for one way around and two for the other.
    const REST: f64 = PI / 9.0;
    const GUESS: [f64; 4] = [REST, -REST, -REST, REST];
    const SMALL: f64 = 1e-4;
    let most = 2.0 * light.length() * PADDLE * ARM;
    if most == 0.0 {
        return GUESS;
    }
    let torque = |(mast, angle)| on_paddle(light, mast, angle).1 / most;
    let mut angles = GUESS;
    for _ in 0..12 {
        let now: DVec3 = MASTS.into_iter().zip(angles).map(torque).sum();
        let missing = wish / most - now;
        let slopes: [DVec3; 4] = std::array::from_fn(|paddle| {
            let (mast, angle) = (MASTS[paddle], angles[paddle]);
            (torque((mast, angle + SMALL)) - torque((mast, angle - SMALL)))
                / (2.0 * SMALL)
        });
        // The smallest change that does it. The number on the diagonal keeps a paddle quiet
        // that can do nothing.
        let work = slopes.iter().fold(DMat3::IDENTITY * 1e-4, |sum, slope| {
            sum + DMat3::from_cols(slope * slope.x, slope * slope.y, slope * slope.z)
        });
        let way = work.inverse() * missing;
        for (angle, slope) in angles.iter_mut().zip(slopes) {
            let change = slope.dot(way).clamp(-0.5, 0.5);
            *angle = (*angle + change).clamp(-FRAC_PI_2, FRAC_PI_2);
        }
    }
    angles
}
// ANCHOR_END: aim

// ANCHOR: words
/// What a script can say to a sail.
const WORDS: &[(&str, Deed)] = &[("set_paddle", set_paddle)];

/// Moves a paddle, from 1 to 4, to a place between −1 and 1. C++: `sailSetPaddle`.
fn set_paddle(world: &mut World, ship: Entity, numbers: &[f64]) {
    let &[number, place] = numbers else { return };
    if let Some(mut paddles) = world.get_mut::<Paddles>(ship) {
        paddles.is_held = true;
    }
    let states = world.get_mut::<AnimationStates>(ship);
    if let Some(mut states) = states
        && let Some(paddle) = states.0.get_mut((number as usize).wrapping_sub(1))
    {
        paddle.state = (0.5 * (place + 1.0)).clamp(0.0, 1.0);
        paddle.speed = 0.0;
    }
}
// ANCHOR_END: words

// ANCHOR: steer
/// What the system that moves the paddles has to know about a sail.
#[derive(QueryData)]
#[query_data(mutable)]
struct Sailor {
    pilot: &'static Pilot,
    light: &'static Sunshine,
    attitude: &'static Attitude,
    rigid: &'static Rigid,
    mass: &'static Mass,
    states: &'static mut AnimationStates,
    paddles: &'static mut Paddles,
}

/// Turns the paddles so that the sail turns as fast as the stick says. If nobody
/// touches the stick, it stops.
// DIVERGES: in the original only a script can move the paddles.
fn steer(clock: Res<Clock>, mut sails: Query<Sailor>) {
    /// The rate for a stick at its end, in radians per second: a fifth of a degree.
    const FASTEST: f64 = 0.0035;
    /// In so many seconds the wrong part of a rate should be gone.
    const PATIENCE: f64 = 10.0;
    /// How much of its way a paddle goes in a second.
    const SPEED: f64 = 0.1;
    for mut sail in &mut sails {
        let stick = sail.pilot.stick();
        if sail.paddles.is_held && stick == DVec3::ZERO {
            continue;
        }
        sail.paddles.is_held = false;
        let wrong = stick * FASTEST - sail.attitude.0.spin;
        // The paddles answer a step later. If this corrected everything in a single
        // step, it would correct the same mistake twice, and the sail would begin to
        // tumble.
        let time = PATIENCE.max(4.0 * clock.step());
        let wish = wrong * sail.rigid.0.inertia * sail.mass.0 / time;
        // More than half of what one paddle can do is not to be had around every axis.
        let light = sail.light.0;
        let most = light.length() * PADDLE * ARM;
        let angles = aim(light, wish.clamp_length_max(most));
        for (paddle, angle) in sail.states.0.iter_mut().zip(angles) {
            paddle.send(0.5 + angle / PI, SPEED);
        }
    }
}
// ANCHOR_END: steer

#[cfg(test)]
mod tests {
    use orbiter_core::constants::ASTRONOMICAL_UNIT;
    use orbiter_core::radiation::momentum_flux;
    use orbiter_core::vessel::Group;
    use orbiter_sim::pilot::Control;
    use orbiter_sim::trial::Trial;
    use orbiter_sim::turning::{Pointing, point};

    use super::*;

    fn sail() -> Trial {
        let trial = Trial::new(plugin, "nowhere", "SolarSail", Notes::default());
        trial.expect("a sail")
    }

    // ANCHOR: test_original
    /// The normals as the original computes them, and the picture that people see.
    #[test]
    fn a_paddle_points_where_its_picture_points() {
        let animations = design().animations;
        for state in [0.0, 0.2, 0.5, 0.9] {
            let angle = PI * (state - 0.5);
            let (sin, cos) = angle.sin_cos();
            let [upright, level] =
                [DVec3::new(-sin, 0.0, cos), DVec3::new(0.0, sin, cos)];
            let original = [upright, level, upright, level];
            let pictures = animations.changes(&[state; 4]);
            for ((mast, original), picture) in
                MASTS.into_iter().zip(original).zip(pictures)
            {
                assert!(normal(mast, angle).distance(original) < 1e-12);
                let seen = picture.transform_vector3(DVec3::Z);
                assert!(seen.distance(original) < 1e-12, "{seen} {original}");
            }
        }
    }
    // ANCHOR_END: test_original

    // ANCHOR: test_stick
    #[test]
    fn the_stick_turns_the_sail_and_it_stops_again() {
        for (group, axis) in [
            (Group::PitchUp, DVec3::X),
            (Group::YawLeft, DVec3::Y),
            (Group::BankRight, DVec3::Z),
        ] {
            // With the light from behind, and from ahead.
            for facing in [DQuat::IDENTITY, DQuat::from_rotation_y(PI)] {
                let mut trial = sail();
                let pointing = Pointing {
                    attitude: Some(facing),
                    ..default()
                };
                point(trial.app.world_mut(), trial.ship, pointing);
                // The light needs two minutes to turn it as fast as this.
                for _ in 0..180 {
                    let world = trial.app.world_mut();
                    let mut pilot =
                        world.get_mut::<Pilot>(trial.ship).expect("a pilot");
                    pilot.hold(Control::Fire(group), 1.0);
                    trial.fly(1, 1.0);
                }
                let turning = trial.part::<Attitude>().0.spin * 1e3;
                assert!(turning.distance(3.5 * axis) < 0.01, "{group:?}: {turning}");
                trial.fly(240, 1.0);
                let rest = trial.part::<Attitude>().0.spin * 1e3;
                assert!(rest.length() < 0.01, "{group:?}: {rest}");
            }
        }
    }
    // ANCHOR_END: test_stick

    #[test]
    fn a_script_holds_the_paddles_until_somebody_takes_the_stick() {
        let mut trial = sail();
        let words = *trial.part::<Words>();
        let deed = words.deed("set_paddle").expect("a word");
        deed(trial.app.world_mut(), trial.ship, &[2.0, 0.6]);
        trial.fly(5, 1.0);
        let place = |trial: &Trial| trial.part::<AnimationStates>().0[1].state;
        assert_eq!(place(&trial), 0.8);
        // The light turns the sail now, and nobody stops it.
        let turning = trial.part::<Attitude>().0.spin.length();
        assert!(turning > 1e-6, "{turning}");
        let world = trial.app.world_mut();
        let mut pilot = world.get_mut::<Pilot>(trial.ship).expect("a pilot");
        pilot.hold(Control::Fire(Group::PitchUp), 0.1);
        trial.fly(1, 1.0);
        assert_ne!(place(&trial), 0.8);
    }

    #[test]
    fn light_pushes_the_sail_with_seven_newtons() {
        let mut trial = sail();
        trial.fly(1, 1.0);
        let light = trial.part::<Sunshine>().0;
        let usual = momentum_flux(DVec3::Z * ASTRONOMICAL_UNIT);
        assert!(light.distance(usual) < 1e-12);
        let (force, torque) = load(light, [0.0; 4]);
        // The sail and four paddles, two times the momentum of the light.
        let area = PI * RADIUS.powi(2) + 4.0 * PADDLE;
        assert!((force.z / (2.0 * light.z * area) - 1.0).abs() < 1e-12);
        assert!((force.z - 7.4).abs() < 0.1, "{force}");
        assert!(torque.length() < 1e-9);
    }

    // ANCHOR: test_aim
    #[test]
    fn the_paddles_find_the_torque_in_slanted_light() {
        for tilt in [0.0_f64, 20.0, 35.0, 50.0, 145.0, 180.0] {
            for around in [0.0_f64, 30.0, 90.0, 200.0] {
                let (sin, cos) = tilt.to_radians().sin_cos();
                let (up, right) = around.to_radians().sin_cos();
                let light = DVec3::new(sin * right, sin * up, cos) * 4.5e-6;
                let one = 2.0 * light.length() * PADDLE * ARM;
                for wish in [DVec3::X, DVec3::Y, DVec3::Z, DVec3::new(0.5, -0.6, 0.6)] {
                    for size in [0.01, 0.1, 0.2] {
                        let wish = wish * size * one;
                        let (_, torque) = load(light, aim(light, wish));
                        let miss = (torque - wish).length() / one;
                        assert!(miss < 1e-3, "{tilt} {around} {wish}: {miss}");
                    }
                }
            }
        }
    }
    // ANCHOR_END: test_aim
}
