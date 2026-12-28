// harness: run timeout=120
//! A century of the Moon: which methods keep the energy, and which keep the time.
//!
//! Run with: `cargo run -p volume-1 --example ch09_century`

use orbiter_core::bodies::find;
use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::gravity::{StateVector, pull};
use orbiter_core::integrators::{Method, Plan, falling};

/// The Moon's orbit, if the Earth and the Moon were alone.
fn moon() -> Orbit {
    let [earth, moon] =
        ["Earth", "Moon"].map(|name| find(name).expect("in the catalogue"));
    let orbit = moon.orbit.expect("the Moon has one");
    let elements = Elements {
        semi_major_axis: orbit.semi_major_axis,
        eccentricity: orbit.eccentricity,
        ..Elements::default()
    };
    Orbit::new(elements, GRAVITATIONAL_CONSTANT * (earth.mass + moon.mass))
}

/// What is wrong after a flight.
struct Verdict {
    /// The largest relative error of the energy during the last revolution.
    energy: f64,
    /// How far the body is ahead of Kepler's, in degrees.
    ahead: f64,
}

// ANCHOR: fly
/// Flies so many revolutions, with the same number of looks at gravity for every method.
fn fly(orbit: &Orbit, method: Method, revolutions: u32, looks: u32) -> Verdict {
    let gravity = falling(|_, position| pull(-position, orbit.mu));
    let steps = looks / method.looks();
    let step = orbit.period().expect("a closed orbit") / f64::from(steps);
    let start = orbit.state_at(0.0);
    let one = |state: StateVector| method.step(state, step, &gravity);

    let mut state = (0..(revolutions - 1) * steps).fold(start, |state, _| one(state));
    let mut energy = 0.0_f64;
    for _ in 0..steps {
        state = one(state);
        let error = state.energy(orbit.mu) / start.energy(orbit.mu) - 1.0;
        energy = energy.max(error.abs());
    }
    // ANCHOR_END: fly
    let there = Orbit::from_state(state, orbit.mu).elements.mean_longitude;
    let ahead = (there.to_degrees() + 180.0).rem_euclid(360.0) - 180.0;
    Verdict { energy, ahead }
}

fn century(orbit: &Orbit) {
    const LOOKS: u32 = 390;
    let period = orbit.period().expect("a closed orbit");
    let revolutions = (100.0 * 365.25 * DAY / period).round() as u32;
    println!("The Moon with {LOOKS} looks per revolution: error of the energy");
    println!(
        "method  steps/rev.   after 1 rev.   after {revolutions} rev.    ahead by"
    );
    for method in [
        Method::Rk2,
        Method::Rk4,
        Method::Rk8,
        Method::Sy2,
        Method::Sy4,
        Method::Sy8,
    ] {
        let short = fly(orbit, method, 1, LOOKS);
        let long = fly(orbit, method, revolutions, LOOKS);
        println!(
            "{:<6} {:>10} {:>14.1e} {:>17.1e} {:>10.3}°",
            format!("{method:?}"),
            LOOKS / method.looks(),
            short.energy,
            long.energy,
            long.ahead
        );
    }
}

/// The leapfrog with steps that follow the distance: long far away, short nearby.
fn varying_steps() {
    let elements = Elements {
        semi_major_axis: 1.0,
        eccentricity: 0.3,
        ..Elements::default()
    };
    let orbit = Orbit::new(elements, 1.0);
    let gravity = falling(|_, position| pull(-position, 1.0));
    let start = orbit.state_at(0.0);
    println!("The leapfrog with 200 steps per revolution, e = 0.3");
    println!("  revolutions   equal steps   steps that follow the distance");
    for revolutions in [1, 10, 100, 1000] {
        let step = orbit.period().expect("a closed orbit") / 200.0;
        // The largest error during the last revolution.
        let error = |varying: bool| {
            let mut state = start;
            let mut worst = 0.0_f64;
            for count in 0..revolutions * 200 {
                // Near 1 on average.
                let factor = if varying {
                    state.position.length()
                } else {
                    1.0
                };
                state = Method::Sy2.step(state, step * factor, &gravity);
                if count >= (revolutions - 1) * 200 {
                    let error = state.energy(1.0) / start.energy(1.0) - 1.0;
                    worst = worst.max(error.abs());
                }
            }
            worst
        };
        println!(
            "  {revolutions:>11} {:>13.1e} {:>20.1e}",
            error(false),
            error(true)
        );
    }
}

fn plans() {
    println!("What the simulator chooses at 60 pictures per second");
    println!("      warp      step   method   substeps");
    for power in 0..=5 {
        let warp = 10_f64.powi(power);
        let step = warp / 60.0;
        let Plan { method, substeps } = Plan::choose(step, 0.0);
        println!(
            "{warp:>10} {step:>7.2} s {:>8} {substeps:>10}",
            format!("{method:?}")
        );
    }
}

fn main() {
    century(&moon());
    println!();
    varying_steps();
    println!();
    plans();
}
