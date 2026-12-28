// harness: run
//! How exact the methods are, and what the exactness costs.
//!
//! Run with: `cargo run -p volume-1 --example ch08_order`

use orbiter_core::bodies::find;
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::gravity::{StateVector, pull};
use orbiter_core::integrators::{Method, falling};

const METHODS: [Method; 7] = [
    Method::Euler,
    Method::Rk2,
    Method::Rk4,
    Method::Rk5,
    Method::Rk6,
    Method::Rk7,
    Method::Rk8,
];

// ANCHOR: error
/// How far from its start a ship is after one revolution in so many steps, in meters.
/// Kepler's answer is 0.
fn error(orbit: &Orbit, method: Method, steps: u32) -> f64 {
    let period = orbit.period().expect("a closed orbit");
    let step = period / f64::from(steps);
    let gravity = falling(|_, position| pull(-position, orbit.mu));
    let start = orbit.state_at(0.0);
    let end = (0..steps).fold(start, |state, _| method.step(state, step, &gravity));
    end.position.distance(start.position)
}
// ANCHOR_END: error

/// A length in the unit that suits it.
fn length(meters: f64) -> String {
    match meters {
        m if m >= 1e5 => format!("{:.0} km", m / 1e3),
        m if m >= 1e3 => format!("{:.1} km", m / 1e3),
        m if m >= 1.0 => format!("{m:.1} m"),
        m if m >= 1e-3 => format!("{:.1} mm", m * 1e3),
        m if m >= 1e-6 => format!("{:.1} µm", m * 1e6),
        _ => "< 1 µm".to_owned(),
    }
}

fn low_orbit(orbit: &Orbit) {
    println!("One revolution at 400 km: where the ship is afterward");
    print!("   step   ");
    for method in METHODS {
        print!("{:>10}", format!("{method:?}"));
    }
    println!();
    let period = orbit.period().expect("a closed orbit");
    for divisor in [5546, 554, 184, 92, 46, 23] {
        print!("{:>6.0} s  ", period / f64::from(divisor));
        for method in METHODS {
            print!("{:>10}", length(error(orbit, method, divisor)));
        }
        println!();
    }
}

// ANCHOR: measure
/// The order of a method, measured: how the error changes when the steps are halved.
fn measured_order(orbit: &Orbit, method: Method, steps: u32) -> f64 {
    (error(orbit, method, steps) / error(orbit, method, 2 * steps)).log2()
}
// ANCHOR_END: measure

fn orders(orbit: &Orbit) {
    println!("method   looks per step   measured order   looks for an error below 1 m");
    for (method, steps) in METHODS
        .into_iter()
        .zip([200_000, 4000, 250, 500, 100, 50, 40])
    {
        let enough = (1..).map(|i| 1.1_f64.powi(i).ceil() as u32).find(|&steps| {
            // Euler's method needs more steps than anybody wants to wait for.
            steps > 10_000_000 || error(orbit, method, steps) < 1.0
        });
        let cost = match enough {
            Some(steps) if steps <= 10_000_000 => (steps * method.looks()).to_string(),
            _ => "more than 10 million".to_owned(),
        };
        println!(
            "{:<6} {:>16} {:>16.2} {cost:>30}",
            format!("{method:?}"),
            method.looks(),
            measured_order(orbit, method, steps),
        );
    }
}

// ANCHOR: engine
/// A ship with an engine that pushes forward: no formula knows its path.
fn with_an_engine(start: StateVector, mu: f64, thrust: f64) {
    let powered = |_: f64, state: StateVector| {
        let mut rate = falling(|_, position| pull(-position, mu))(0.0, state);
        rate.acceleration += state.velocity.normalize() * thrust;
        rate
    };
    // ANCHOR_END: engine
    println!("Ten minutes with an engine that gives {thrust} m/s²");
    let fly = |method: Method, steps: u32| {
        (0..steps).fold(start, |state, _| {
            method.step(state, 600.0 / f64::from(steps), powered)
        })
    };
    let best = fly(Method::Rk8, 600);
    for (method, steps) in [(Method::Rk2, 60), (Method::Rk4, 60), (Method::Rk8, 6)] {
        let end = fly(method, steps);
        println!(
            "  {:<4} with {steps:>2} steps: {:>9} from the best answer",
            format!("{method:?}"),
            length(end.position.distance(best.position))
        );
    }
    let gained = best.velocity.length() - start.velocity.length();
    println!(
        "  the ship is {gained:+.0} m/s faster, not {:+.0}",
        thrust * 600.0
    );
}

fn main() {
    let earth = find("Earth").expect("in the catalogue");
    let circle = Elements {
        semi_major_axis: earth.radius + 400e3,
        ..Elements::default()
    };
    let low = Orbit::new(circle, earth.mu());
    low_orbit(&low);
    println!();
    orders(&low);
    println!();
    with_an_engine(low.state_at(0.0), earth.mu(), 2.0);
}
