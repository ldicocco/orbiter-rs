// harness: run
//! Two numbers that do not change along an orbit, and what they foretell.
//!
//! Run with: `cargo run -p volume-1 --example ch05_energy`

use std::f64::consts::{PI, TAU};

use orbiter_core::bodies::{Body, find};
use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::{StateVector, pull};

// ANCHOR: turning
/// The lowest and the highest distance from the center, from the invariants alone. The
/// second one is missing if the ship does not come back.
fn turning_points(state: &StateVector, mu: f64) -> (f64, Option<f64>) {
    let energy = state.energy(mu);
    let momentum = state.angular_momentum().length();
    let root = (mu * mu + 2.0 * energy * momentum * momentum).sqrt();
    let lowest = momentum * momentum / (mu + root);
    let highest = (energy < 0.0).then_some((mu + root) / (-2.0 * energy));
    (lowest, highest)
}
// ANCHOR_END: turning

/// One step of Chapter 1: gravity changes the velocity, and the new velocity moves the
/// ship.
fn step(state: &mut StateVector, mu: f64, seconds: f64) {
    state.velocity += pull(-state.position, mu) * seconds;
    state.position += state.velocity * seconds;
}

/// The same with the lines exchanged.
fn wrong_step(state: &mut StateVector, mu: f64, seconds: f64) {
    let velocity = state.velocity;
    state.velocity += pull(-state.position, mu) * seconds;
    state.position += velocity * seconds;
}

/// A ship 400 km above the Earth, moving this fast and this many degrees upward.
fn throw(earth: &Body, speed: f64, degrees: f64) -> StateVector {
    let (sin, cos) = degrees.to_radians().sin_cos();
    StateVector {
        position: DVec3::Y * (earth.radius + 400e3),
        velocity: DVec3::new(cos, sin, 0.0) * speed,
    }
}

/// What the invariants foretell, and what a flight of two days finds.
fn forecasts(earth: &Body) {
    let altitude = |distance: f64| (distance - earth.radius) / 1e3;
    println!(
        "                     energy   momentum    foretold, km         flown, km"
    );
    println!(
        "  km/s  direction     MJ/kg  10^9 m²/s   lowest  highest   lowest  highest"
    );
    for (speed, degrees) in [
        (7.673, 0.0),
        (9.0, 0.0),
        (9.0, 20.0),
        (10.5, 0.0),
        (11.0, 0.0),
        (11.0, 20.0),
    ] {
        let mut state = throw(earth, speed * 1e3, degrees);
        let mu = earth.mu();
        let (lowest, highest) = turning_points(&state, mu);
        let foretold =
            highest.map_or("-".to_owned(), |r| format!("{:.0}", altitude(r)));
        print!(
            "{speed:>6} {degrees:>8}°  {:>8.2} {:>10.2} {:>8.0} {foretold:>8}",
            state.energy(mu) / 1e6,
            state.angular_momentum().length() / 1e9,
            altitude(lowest),
        );
        let (mut low, mut high) = (f64::INFINITY, 0.0_f64);
        for _ in 0..(2.0 * DAY / 0.1) as u32 {
            step(&mut state, mu, 0.1);
            let distance = state.position.length();
            (low, high) = (low.min(distance), high.max(distance));
        }
        let away = highest.is_none().then_some("leaves".to_owned());
        println!(
            " {:>8.0} {:>8}",
            altitude(low),
            away.unwrap_or(format!("{:.0}", altitude(high)))
        );
    }
}

/// The invariants as judges: two programs that differ in the order of two lines.
fn judges(earth: &Body) {
    let mu = earth.mu();
    let start = throw(earth, 9e3, 0.0);
    let (lowest, highest) = turning_points(&start, mu);
    let a = (lowest + highest.expect("a closed orbit")) / 2.0;
    let period = TAU * (a.powi(3) / mu).sqrt();
    let steps = period.round() as u32;
    println!("              as in Chapter 1            lines exchanged");
    println!("  orbits     energy     momentum       energy     momentum");
    type Step = fn(&mut StateVector, f64, f64);
    let methods: [Step; 2] = [step, wrong_step];
    let mut states = [start; 2];
    for quarter in 1..=8 {
        print!("{:>8}", f64::from(quarter) / 4.0);
        for (state, method) in states.iter_mut().zip(methods) {
            for _ in 0..steps / 4 {
                method(state, mu, 1.0);
            }
            let energy = state.energy(mu) / start.energy(mu) - 1.0;
            let momentum = state.angular_momentum().length()
                / start.angular_momentum().length()
                - 1.0;
            print!("  {energy:>10.1e} {momentum:>12.1e}");
        }
        println!();
    }
}

/// The month, if only the Earth pulled, and with both masses.
fn month() {
    let [earth, moon] =
        ["Earth", "Moon"].map(|name| find(name).expect("in the catalogue"));
    let a = moon.orbit.expect("the Moon has one").semi_major_axis;
    let share = moon.mass / (earth.mass + moon.mass);
    println!(
        "The Earth's center is {:.0} km from the center of mass.",
        share * a / 1e3
    );
    for (text, mass) in [
        ("the Earth alone", earth.mass),
        ("both masses", earth.mass + moon.mass),
    ] {
        let period = TAU * (a.powi(3) / (GRAVITATIONAL_CONSTANT * mass)).sqrt();
        println!("  a month with {text:<16} {:.3} days", period / DAY);
    }
}

// ANCHOR: shell
/// The pull of a thin spherical shell with radius 1 and μ = 1, at a distance from its
/// center: the sum of the pulls of many rings.
fn shell(distance: f64) -> f64 {
    const RINGS: u32 = 100_000;
    let width = PI / f64::from(RINGS);
    (0..RINGS)
        .map(|ring| {
            let (sin, cos) = ((f64::from(ring) + 0.5) * width).sin_cos();
            let share = sin * width / 2.0;
            let ahead = distance - cos;
            share * ahead / (ahead * ahead + sin * sin).powf(1.5)
        })
        .sum()
}
// ANCHOR_END: shell

fn main() {
    let earth = find("Earth").expect("in the catalogue");
    forecasts(earth);
    println!();
    judges(earth);
    println!();
    month();
    println!();
    println!("The pull of a shell with radius 1, and of a point in its center");
    for distance in [0.3, 0.9, 1.1, 2.0, 10.0] {
        let point = pull(DVec3::X * distance, 1.0).length();
        println!(
            "  at {distance:>4}: {:>9.6}  {point:>9.6}",
            shell(distance).abs()
        );
    }
}
