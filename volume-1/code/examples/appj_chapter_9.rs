// harness: run
//! The programs for Volume 1, Appendix J, Chapter 9.
//!
//! Run with: `cargo run -p volume-1 --example appj_chapter_9`

use orbiter_core::bodies::find;
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::gravity::pull;
use orbiter_core::integrators::{Method, Plan, falling};

// ANCHOR: back
/// Flies so many steps forward and the same number backward, and returns how far from the
/// start the ship is then, in meters.
fn there_and_back(orbit: &Orbit, method: Method, steps: u32, step: f64) -> f64 {
    let gravity = falling(|_, position| pull(-position, orbit.mu));
    let fly = |start, step| {
        (0..steps).fold(start, |state, _| method.step(state, step, &gravity))
    };
    let start = orbit.state_at(0.0);
    let back = fly(fly(start, step), -step);
    back.position.distance(start.position)
}
// ANCHOR_END: back

fn main() {
    let earth = find("Earth").expect("in the catalogue");
    let elements = Elements {
        semi_major_axis: earth.radius + 400e3,
        ..Elements::default()
    };
    let orbit = Orbit::new(elements, earth.mu());
    println!("Exercise 3: 1000 steps of a minute forward, and 1000 backward");
    for method in [
        Method::Euler,
        Method::Rk2,
        Method::Rk4,
        Method::Sy2,
        Method::Sy4,
    ] {
        let error = there_and_back(&orbit, method, 1000, 60.0);
        println!("  {:<6} {error:>10.1e} m", format!("{method:?}"));
    }
    println!();
    println!("Exercise 4: one revolution at 400 km, at 60 pictures per second");
    let gravity = falling(|_, position| pull(-position, orbit.mu));
    let period = orbit.period().expect("a closed orbit");
    for warp in [100.0, 1e3, 1e4, 1e5] {
        let Plan { method, substeps } = Plan::choose(warp / 60.0, 0.0);
        let step = warp / 60.0 / f64::from(substeps);
        let steps = (period / step).round();
        let end = (0..steps as u32).fold(orbit.state_at(0.0), |state, _| {
            method.step(state, step, &gravity)
        });
        let error = end.position.distance(orbit.state_at(steps * step).position);
        println!(
            "  warp {warp:>6}: {method:?}, {steps:>4} steps of {step:>6.2} s, \
             error {:>7.3} mm",
            error * 1e3
        );
    }
}
