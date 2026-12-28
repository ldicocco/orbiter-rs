// harness: run
//! The programs for Volume 1, Appendix J, Chapter 8.
//!
//! Run with: `cargo run -p volume-1 --example appj_chapter_8`

use std::f64::consts::TAU;

use orbiter_core::bodies::find;
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::gravity::{StateVector, pull};
use orbiter_core::integrators::{Method, Motion, Rate, falling};

/// A circle 400 km above the Earth.
fn low_orbit() -> Orbit {
    let earth = find("Earth").expect("in the catalogue");
    let elements = Elements {
        semi_major_axis: earth.radius + 400e3,
        ..Elements::default()
    };
    Orbit::new(elements, earth.mu())
}

/// The distance from the start after one revolution.
fn error(steps: u32, one_step: impl Fn(StateVector, f64) -> StateVector) -> f64 {
    let orbit = low_orbit();
    let step = orbit.period().expect("a circle") / f64::from(steps);
    let start = orbit.state_at(0.0);
    let end = (0..steps).fold(start, |state, _| one_step(state, step));
    end.position.distance(start.position)
}

// ANCHOR: heun
/// Heun's method: the mean of the rates at the beginning and at Euler's end.
fn heun<S: Motion>(state: S, step: f64, rate: impl Fn(f64, S) -> S::Rate) -> S {
    let first = rate(0.0, state);
    let second = rate(step, state.moved(first, step));
    state.moved(first, step / 2.0).moved(second, step / 2.0)
}
// ANCHOR_END: heun

fn order_of_heun() {
    let mu = low_orbit().mu;
    let gravity = falling(|_, position| pull(-position, mu));
    let errors = [1000, 2000, 4000]
        .map(|steps| error(steps, |state, step| heun(state, step, &gravity)));
    println!("Exercise 2: Heun's method with 1000, 2000 and 4000 steps");
    println!(
        "  errors {:.0} m, {:.0} m, {:.0} m",
        errors[0], errors[1], errors[2]
    );
    println!("  order {:.2}", (errors[1] / errors[2]).log2());
}

fn best_step() {
    let orbit = low_orbit();
    let gravity = falling(|_, position| pull(-position, orbit.mu));
    println!("Exercise 3: RK4, one revolution");
    for steps in [1000, 3000, 10_000, 30_000, 100_000, 1_000_000] {
        let error = error(steps, |state, step| Method::Rk4.step(state, step, &gravity));
        let step = orbit.period().expect("a circle") / f64::from(steps);
        println!("  {step:>7.4} s: {:>9.3} µm", error * 1e6);
    }
}

// ANCHOR: cooling
/// The temperature of a cup of tea above that of the room.
#[derive(Clone, Copy)]
struct Tea(f64);

impl Motion for Tea {
    type Rate = f64;

    fn moved(self, rate: f64, time: f64) -> Self {
        Self(self.0 + rate * time)
    }
}
// ANCHOR_END: cooling

fn tea() {
    let cooling = |_: f64, Tea(warmth): Tea| -warmth / 600.0;
    let exact = 70.0 * (-1.0_f64).exp();
    println!("Exercise 4: tea, 70 degrees too warm, after ten minutes");
    println!("  exact  {exact:.6}");
    for steps in [1, 2, 4, 8] {
        let step = 600.0 / f64::from(steps);
        let Tea(end) = (0..steps).fold(Tea(70.0), |tea, _| heun(tea, step, cooling));
        println!(
            "  Heun, {steps} steps: {end:.6}, error {:.1e}",
            (end - exact).abs()
        );
    }
}

// ANCHOR: doubling
/// One step of RK4, and an estimate of its error: the same way in two halves.
fn careful_step(
    state: StateVector,
    step: f64,
    rate: &impl Fn(f64, StateVector) -> Rate,
) -> (StateVector, f64) {
    let whole = Method::Rk4.step(state, step, rate);
    let half = Method::Rk4.step(state, step / 2.0, rate);
    let halves = Method::Rk4.step(half, step / 2.0, rate);
    // The two halves have a sixteenth of the error of the whole step.
    let error = whole.position.distance(halves.position) * 16.0 / 15.0;
    (whole, error)
}
// ANCHOR_END: doubling

fn estimate() {
    let orbit = low_orbit();
    let gravity = falling(|_, position| pull(-position, orbit.mu));
    println!("Exercise 5: the error of one step of RK4");
    for step in [10.0, 60.0, 300.0] {
        let (end, estimate) = careful_step(orbit.state_at(0.0), step, &gravity);
        let error = end.position.distance(orbit.state_at(step).position);
        println!("  {step:>3} s: estimated {estimate:.2e} m, true {error:.2e} m");
    }
}

fn main() {
    let period = low_orbit().period().expect("a circle");
    let turn = TAU * 10.0 / period;
    println!("In 10 s the ship turns by {:.2} degrees", turn.to_degrees());
    println!();
    order_of_heun();
    println!();
    best_step();
    println!();
    tea();
    println!();
    estimate();
}
