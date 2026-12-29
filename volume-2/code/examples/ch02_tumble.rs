// harness: run data last-digits=34-35
//! Chapter 2: ships that are left alone with a small disturbance, a wild glider from a
//! scenario, how finely a turn must be divided, and a satellite that the Earth keeps
//! upright.

use std::f64::consts::{LN_2, TAU};

use bevy::prelude::*;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::encke::LongSteps;
use orbiter_core::files::Installation;
use orbiter_core::flight::{Attractor, Field, Flight};
use orbiter_core::frames::turn;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::integrators::Method;
use orbiter_core::rigid::{Craft, RigidBody, Turning};
use orbiter_sim::loading::Loaded;
use orbiter_sim::turning::{Attitude, Rigid};
use orbiter_sim::{SimulationPlugin, advance};

type Failure = Box<dyn std::error::Error>;

// ANCHOR: ships
/// A body with these moments of inertia per kilogram, in m².
const fn body(x: f64, y: f64, z: f64) -> RigidBody {
    RigidBody {
        inertia: DVec3::new(x, y, z),
        damping: 0.0,
    }
}

const GLIDER: RigidBody = body(15.5, 22.1, 7.7);
const SHIPS: [(&str, RigidBody); 3] = [
    ("ShuttlePB", body(2.28, 2.31, 0.79)),
    ("Delta-glider", GLIDER),
    ("ISS", body(395.0, 559.0, 290.0)),
];
// ANCHOR_END: ships

const DEGREE: f64 = TAU / 360.0;

// ANCHOR: over
/// When a free ship turns over that began to turn about `axis`, in seconds. `None` if it
/// does not in ten minutes.
fn turns_over(ship: RigidBody, axis: DVec3) -> Option<f64> {
    const STEP: f64 = 0.1;
    let disturbance = DVec3::ONE - axis;
    let start = Turning {
        attitude: DQuat::IDENTITY,
        spin: (axis * 10.0 + disturbance * 0.1) * DEGREE,
    };
    let later = |turning: &Turning| Some(ship.spun(*turning, STEP));
    std::iter::successors(Some(start), later)
        .take(6000)
        .position(|turning| turning.spin.dot(axis) < 0.0)
        .map(|steps| steps as f64 * STEP)
}
// ANCHOR_END: over

/// The time in which a small disturbance of a turn about `axis` doubles.
fn doubling(ship: RigidBody, axis: usize) -> Option<f64> {
    let j = ship.inertia.to_array();
    let [this, next, last] = [0, 1, 2].map(|i| j[(axis + i) % 3]);
    let square = (next - this) * (this - last) / (next * last);
    (square > 0.0).then(|| LN_2 / (10.0 * DEGREE * square.sqrt()))
}

// ANCHOR: angle
/// How much energy and angular momentum an hour of tumbling changes, if each part of it
/// covers this angle.
fn lost(angle: f64) -> [f64; 2] {
    let start = Turning {
        attitude: DQuat::IDENTITY,
        spin: DVec3::new(10.0, 0.1, 0.0) * DEGREE,
    };
    let part = angle / start.spin.length();
    let rate = |_, turning| GLIDER.rate(turning, DVec3::ZERO);
    let end = (0..(3600.0 / part) as u32)
        .fold(start, |turning, _| Method::Rk8.step(turning, part, rate));
    let change = |what: fn(&RigidBody, DVec3) -> f64| {
        (what(&GLIDER, end.spin) / what(&GLIDER, start.spin) - 1.0).abs()
    };
    [
        change(RigidBody::energy),
        change(|ship, spin| ship.angular_momentum(spin).length()),
    ]
}
// ANCHOR_END: angle

// ANCHOR: upright
/// The angle between the long axis of a satellite and the vertical after each day, in
/// degrees: the largest one within a revolution.
fn swings(ship: RigidBody, days: u32) -> Vec<f64> {
    const MU: f64 = 3.986e14;
    let radius = 6.371e6 + 476e3;
    let speed = (MU / radius).sqrt();
    let earth = Field {
        step: 10.0,
        bodies: vec![Attractor {
            mu: MU,
            ends: [StateVector::default(); 2],
            lumps: None,
        }],
        ..Field::default()
    };
    let flight = Flight {
        center: 0,
        state: StateVector {
            position: DVec3::X * radius,
            velocity: DVec3::Z * speed,
        },
    };
    // One turn per revolution, with the long axis 10 degrees off the vertical.
    let turning = Turning {
        attitude: turn(DVec3::Y * 100.0 * DEGREE),
        spin: DVec3::Y * speed / radius,
    };
    let craft = Craft {
        body: ship,
        push: DVec3::ZERO,
        torque: DVec3::ZERO,
        tides: true,
        load: None,
    };
    let mut state = (flight, turning);
    let mut revolution = || {
        let mut widest = 0.0f64;
        for _ in 0..565 {
            state = state
                .0
                .after_with(state.1, &craft, &earth, LongSteps::Integrate);
            let axis = state.1.attitude * DVec3::Z;
            let angle = axis.angle_between(state.0.state.position);
            widest = widest.max(angle.min(TAU / 2.0 - angle));
        }
        widest / DEGREE
    };
    // Fifteen revolutions are about a day.
    let all: Vec<_> = (0..=days * 15).map(|_| revolution()).collect();
    all.into_iter().step_by(15).collect()
}
// ANCHOR_END: upright

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());

    println!("Left alone with 10 degrees per second and a hundredth of it beside:");
    println!("                axis  J, m²  doubles in   turns over after");
    for (name, ship) in SHIPS {
        for (index, axis) in [DVec3::X, DVec3::Y, DVec3::Z].into_iter().enumerate() {
            let seconds = |time: Option<f64>| {
                time.map_or("never".to_owned(), |time| format!("{time:.1} s"))
            };
            println!(
                "  {name:<13} {:<4} {:5.1}   {:>10}   {:>10}",
                ["x", "y", "z"][index],
                ship.inertia[index],
                seconds(doubling(ship, index)),
                seconds(turns_over(ship, axis)),
            );
        }
    }

    println!("\nSH-02 from the scenario `The rotation model`:");
    println!("  time     w_x     w_y     w_z   energy  momentum and where it points");
    // ANCHOR: scenario
    let path = "Scenarios/Delta-glider/The rotation model.scn";
    let loaded = Loaded::read(&Installation::new(&folder), path)?;
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 });
    loaded.spawn(app.world_mut(), MJD_J2000);
    let mut ships = app.world_mut().query::<(Entity, &Name)>();
    let ship = ships
        .iter(app.world())
        .find_map(|(ship, name)| (&**name == "SH-02").then_some(ship))
        .ok_or("no SH-02")?;
    // The world does not know yet what a Delta-glider is.
    app.world_mut().entity_mut(ship).insert(Rigid(GLIDER));
    for frame in 0..=60 * 12 {
        if frame % 60 == 0 {
            let Attitude(turning) = app.world().get(ship).ok_or("no attitude")?;
            let [x, y, z] = (turning.spin / DEGREE).to_array();
            let momentum = GLIDER.angular_momentum(turning.spin);
            let outside = turning.attitude * momentum.normalize();
            println!(
                "  {:2} s  {x:6.1}  {y:6.1}  {z:6.1}  {:7.3}  {:8.3}  {outside:.4}",
                frame / 60,
                GLIDER.energy(turning.spin),
                momentum.length(),
            );
        }
        advance(app.world_mut(), 1.0 / 60.0);
    }
    // ANCHOR_END: scenario

    println!("\nAn hour of tumbling in parts of this size, with RK8:");
    println!("  angle    energy   momentum");
    for angle in [90.0, 60.0, 40.0, 20.0, 10.0] {
        let [energy, momentum] = lost(angle * DEGREE);
        println!("  {angle:4.0}°  {energy:8.0e}   {momentum:8.0e}");
    }

    println!(
        "\nLDEF, 10 degrees off the vertical, its largest swing now and after each day:"
    );
    let ldef = |damping| RigidBody {
        damping,
        ..body(11.7, 11.7, 2.85)
    };
    for (name, damping) in [("without damping", 0.0), ("with damping", 10.0)] {
        let days: Vec<_> = swings(ldef(damping), 5)
            .into_iter()
            .map(|angle| format!("{angle:4.1}°"))
            .collect();
        println!("  {name:<16} {}", days.join("  "));
    }
    Ok(())
}
