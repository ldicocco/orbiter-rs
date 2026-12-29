// harness: run last-digits=16
//! The numbers and the programs for Volume 1, Appendix J, Chapter 6.
//!
//! Run with: `cargo run -p volume-1 --example appj_chapter_6`

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use orbiter_core::bodies::find;
use orbiter_core::kepler::{
    eccentric_from_mean, eccentric_from_true, mean_from_eccentric, true_from_eccentric,
};

/// Exercise 1: the orbit that keeps up with the ground.
fn geostationary() {
    let earth = find("Earth").expect("in the catalogue");
    let radius = (earth.mu() * (earth.rotation / TAU).powi(2)).cbrt();
    println!("Exercise 1: one revolution per turn of the Earth");
    println!(
        "  {:.0} km from the center, {:.0} km above the ground",
        radius / 1e3,
        (radius - earth.radius) / 1e3
    );
}

/// Exercise 2: the time in the two halves of the Earth's orbit.
fn half_years() {
    const E: f64 = 0.0167;
    const YEAR: f64 = 365.2564;
    let near = mean_from_eccentric(eccentric_from_true(FRAC_PI_2, E), E) / PI;
    println!("Exercise 2: the year, cut at a right angle to the periapsis");
    println!(
        "  the near half {:.1} days, the far half {:.1} days",
        near * YEAR,
        (1.0 - near) * YEAR
    );
}

// ANCHOR: bisection
/// Kepler's equation without a derivative, and the number of looks at it.
fn by_bisection(mean: f64, e: f64) -> (f64, u32) {
    let (mut low, mut high) = (0.0, PI);
    let mut looks = 0;
    while high - low > 1e-14 {
        let middle = 0.5 * (low + high);
        looks += 1;
        if mean_from_eccentric(middle, e) < mean {
            low = middle;
        } else {
            high = middle;
        }
    }
    (0.5 * (low + high), looks)
}
// ANCHOR_END: bisection

fn bisection() {
    println!("Exercise 3: M = 1, e = 0.5");
    let (angle, looks) = by_bisection(1.0, 0.5);
    println!("  bisection: {angle:.14} after {looks} looks");
    println!("  Newton:    {:.14}", eccentric_from_mean(1.0, 0.5, None));
}

// ANCHOR: starts
/// The number of steps from a first guess to the solution, or `None` after 50.
fn steps_from(first: f64, mean: f64, e: f64) -> Option<usize> {
    let guesses = std::iter::successors(Some(first), |&guess| {
        let missing = mean - mean_from_eccentric(guess, e);
        Some(guess + missing / (1.0 - e * guess.cos()))
    });
    guesses
        .take(50)
        .position(|guess| (mean - mean_from_eccentric(guess, e)).abs() < 1e-14)
}
// ANCHOR_END: starts

fn first_guesses() {
    println!("Exercise 4: the most steps for any M, and how often there is no end");
    println!("      e      from M        from π     from M + e sin M");
    for e in [0.1, 0.5, 0.9, 0.99] {
        type First = fn(f64, f64) -> f64;
        let firsts: [First; 3] =
            [|mean, _| mean, |_, _| PI, |mean, e| mean + e * mean.sin()];
        print!("  {e:>5}");
        for first in firsts {
            let counts = (1..1000).map(|i| {
                let mean = PI * f64::from(i) / 1000.0;
                steps_from(first(mean, e), mean, e)
            });
            let lost = counts.clone().filter(Option::is_none).count();
            let most = counts.flatten().max().unwrap_or_default();
            print!("  {most:>6} / {lost:<3}");
        }
        println!();
    }
}

/// Exercise 5: two formulas for the true anomaly of an open orbit.
fn open_orbit() {
    let e = 1.5_f64;
    println!("Exercise 5: the true anomaly for e = 1.5");
    for power in [1, 4, 7, 8, 9] {
        let eccentric = 10_f64.powi(-power);
        let cosine = (e - eccentric.cosh()) / (e * eccentric.cosh() - 1.0);
        println!(
            "  E = 1e-{power}: arc cosine {:.10e}, arc tangent {:.10e}",
            cosine.acos(),
            true_from_eccentric(eccentric, e)
        );
    }
}

fn main() {
    geostationary();
    println!();
    half_years();
    println!();
    bisection();
    println!();
    first_guesses();
    println!();
    open_orbit();
}
