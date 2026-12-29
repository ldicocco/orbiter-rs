// harness: run
//! Appendix E: answers to the exercises of Chapter 15.

use orbiter_core::bodies::find;
use orbiter_core::composite::{Composite, Member, Together};
use orbiter_core::docking::mated;
use orbiter_core::frames::Frame;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::rigid::{RigidBody, Turning};
use orbiter_core::ships::{delta_glider, shuttle_pb};
use orbiter_core::vessel::Group;

const GLIDER: f64 = 16_760.0;
const SHUTTLE: f64 = 1_250.0;

/// A ship that is left alone at the center, with this velocity.
fn flying(velocity: DVec3) -> StateVector {
    StateVector {
        position: DVec3::ZERO,
        velocity,
    }
}

// ANCHOR: spring
/// The speeds and the spins in °/s with which a glider and a ShuttlePB part, if the spring in
/// the port pushes them where the port is.
fn pushed_apart(speed: f64) -> ([[f64; 2]; 2], f64) {
    let ships = [(delta_glider(false), GLIDER), (shuttle_pb(), SHUTTLE)];
    let frame = mated(&ships[0].0.ports[0], &ships[1].0.ports[0]);
    // Both get the same push, in opposite directions.
    let push = speed / (1.0 / GLIDER + 1.0 / SHUTTLE);
    let parts = ships.map(|(design, mass)| {
        let port = design.ports[0];
        let inertia = design.inertia.unwrap_or(DVec3::ONE);
        let impulse = -port.direction * push;
        let spin = impulse.cross(port.place) / (inertia * mass);
        let body = RigidBody {
            inertia,
            damping: 0.0,
        };
        (mass, body, impulse / mass, spin)
    });
    // What the pair has together after this, if it had nothing before.
    let frames = [Frame::default(), frame];
    let motions: Vec<_> = parts
        .iter()
        .zip(frames)
        .map(|(&(mass, body, velocity, spin), frame)| {
            let state = StateVector {
                position: frame.origin,
                velocity: frame.rotation * velocity,
            };
            let turning = Turning {
                attitude: frame.rotation,
                spin,
            };
            (mass, body, state, turning)
        })
        .collect();
    let momentum = Together::new(&motions).momentum.length();
    let numbers = parts
        .map(|(_, _, velocity, spin)| [velocity.length(), spin.length().to_degrees()]);
    (numbers, momentum)
}
// ANCHOR_END: spring

// ANCHOR: hold
/// The angular acceleration about x that a group of the glider gives to the pair, in °/s².
fn nose_up(group: Group) -> f64 {
    let (glider, shuttle) = (delta_glider(false), shuttle_pb());
    let member = |design: &orbiter_core::vessel::Design, frame, mass| Member {
        frame,
        mass,
        body: RigidBody {
            inertia: design.inertia.unwrap_or(DVec3::ONE),
            damping: 0.0,
        },
    };
    let small = mated(&glider.ports[0], &shuttle.ports[0]);
    let whole = Composite::new(&[
        member(&glider, Frame::default(), GLIDER),
        member(&shuttle, small, SHUTTLE),
    ]);
    let members = glider.groups.iter().find(|(kind, _)| *kind == group);
    let engines = members.into_iter().flat_map(|(_, members)| members);
    let torque: DVec3 = engines
        .map(|&number| glider.thrusters[number].engine)
        .map(|engine| {
            let force = engine.direction * engine.thrust;
            force.cross(engine.place - whole.center)
        })
        .sum();
    (whole.tensor.inverse() * torque / whole.mass)
        .x
        .to_degrees()
}
// ANCHOR_END: hold

fn main() {
    println!("Exercise 1");
    let body = RigidBody {
        inertia: DVec3::ONE,
        damping: 0.0,
    };
    let ships = [(SHUTTLE, DVec3::Z * 0.1), (450e3, DVec3::ZERO)]
        .map(|(mass, velocity)| (mass, body, flying(velocity), Turning::default()));
    let after = Together::new(&ships).center.velocity.length();
    let energy = |mass: f64, speed: f64| mass * speed * speed / 2.0;
    println!("together {:.3} mm/s", after * 1e3);
    let [before, now] = [energy(SHUTTLE, 0.1), energy(SHUTTLE + 450e3, after)];
    println!("energy {before:.2} J, then {now:.3} J");

    println!("\nExercise 3");
    let ([glider, shuttle], momentum) = pushed_apart(0.2);
    for (name, [speed, spin]) in [("glider", glider), ("shuttle", shuttle)] {
        println!("{name:<8} {speed:.4} m/s, {spin:.3} °/s");
    }
    println!("momentum {momentum:.1} kg·m²/s");

    println!("\nExercise 4");
    let [main, up] = [Group::Main, Group::PitchUp].map(nose_up);
    println!("main engines {main:.2} °/s², small thrusters for nose up {up:.2} °/s²");
    println!("needed: {:.0} %", 100.0 * -main / up);

    println!("\nExercise 5");
    let pair = GLIDER + SHUTTLE;
    let common = 0.1 * GLIDER / (GLIDER + pair);
    let earth = find("Earth").expect("a body");
    let period = earth.circular_period(407e3);
    println!("missing velocity: {:.1} mm/s", common * 1e3);
    let drift = 3.0 * common * period;
    println!("after one revolution: {drift:.0} m");
}
