// harness: run last-digits=24-26,28
//! Where a ship is at a given time: Kepler's equation, solved and used.
//!
//! Run with: `cargo run -p volume-1 --example ch06_kepler`

use std::f64::consts::{PI, TAU};

use orbiter_core::bodies::find;
use orbiter_core::constants::{ASTRONOMICAL_UNIT, DAY};
use orbiter_core::kepler::{
    eccentric_from_mean, mean_from_eccentric, true_from_eccentric,
};

const YEAR: f64 = 365.25 * DAY;

/// The size and shape of an orbit around the Sun or a planet.
#[derive(Clone, Copy)]
struct Ellipse {
    a: f64,
    e: f64,
    mu: f64,
}

// ANCHOR: ellipse
impl Ellipse {
    fn period(self) -> f64 {
        TAU * (self.a.powi(3) / self.mu).sqrt()
    }

    /// The eccentric anomaly `time` seconds after the periapsis.
    fn eccentric(self, time: f64) -> f64 {
        let mean = TAU * time / self.period();
        eccentric_from_mean(mean, self.e, None)
    }

    fn distance(self, eccentric: f64) -> f64 {
        self.a * (1.0 - self.e * eccentric.cos())
    }

    /// From the energy: v²/2 - μ/r = -μ/2a.
    fn speed(self, distance: f64) -> f64 {
        (self.mu * (2.0 / distance - 1.0 / self.a)).sqrt()
    }
}
// ANCHOR_END: ellipse

/// Halley's comet, with the elements of its passage in 1986.
fn halley() -> Ellipse {
    Ellipse {
        a: 17.834 * ASTRONOMICAL_UNIT,
        e: 0.96714,
        mu: find("Sun").expect("in the catalogue").mu(),
    }
}

fn timetable(comet: Ellipse) {
    println!(
        "Halley's comet: {:.1} years per orbit",
        comet.period() / YEAR
    );
    println!("  years        M        E        ν        r, AU    km/s");
    for years in [0.0, 0.1, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 37.67] {
        let eccentric = comet.eccentric(years * YEAR);
        let distance = comet.distance(eccentric);
        println!(
            "{years:>7} {:>7.2}° {:>7.2}° {:>7.2}° {:>9.3} {:>8.2}",
            (TAU * years * YEAR / comet.period()).to_degrees(),
            eccentric.to_degrees(),
            true_from_eccentric(eccentric, comet.e).to_degrees(),
            distance / ASTRONOMICAL_UNIT,
            comet.speed(distance) / 1e3,
        );
    }
}

/// The share of the time that is spent farther away than `distance`.
fn share_beyond(comet: Ellipse, distance: f64) -> f64 {
    let eccentric = ((1.0 - distance / comet.a) / comet.e).acos();
    1.0 - mean_from_eccentric(eccentric, comet.e) / PI
}

// ANCHOR: newton
/// Newton's method as it stands in every textbook, with all its guesses.
fn newton(mean: f64, e: f64) -> impl Iterator<Item = f64> {
    std::iter::successors(Some(mean), move |&guess| {
        let missing = mean - mean_from_eccentric(guess, e);
        Some(guess + missing / (1.0 - e * guess.cos()))
    })
}
// ANCHOR_END: newton

fn guesses() {
    let cases = [(1.0, 0.0167), (1.0, 0.5), (0.05, 0.96714)];
    let solutions = cases.map(|(mean, e)| eccentric_from_mean(mean, e, None));
    println!("Error of the guess after every step of Newton's method");
    print!("  step");
    for (mean, e) in cases {
        print!("   {:>18}", format!("M = {mean}, e = {e}"));
    }
    println!();
    for step in 0..=9 {
        print!("{step:>6}");
        for ((mean, e), solution) in cases.into_iter().zip(solutions) {
            let guess = newton(mean, e).nth(step).expect("it never ends");
            print!("   {:>18.1e}", (guess - solution).abs());
        }
        println!();
    }
}

/// The same moments, asked in two ways: from nothing, and from the answer before.
fn memory(comet: Ellipse) {
    const MOMENTS: u32 = 10_000;
    let mut guess = None;
    let mut different = 0;
    let mut largest = 0.0_f64;
    for moment in 0..MOMENTS {
        let mean = TAU * f64::from(moment) / f64::from(MOMENTS);
        let fresh = eccentric_from_mean(mean, comet.e, None);
        let remembered = eccentric_from_mean(mean, comet.e, guess);
        guess = Some(remembered);
        different += u32::from(fresh != remembered);
        largest = largest.max((fresh - remembered).abs());
    }
    println!(
        "Of {MOMENTS} moments, {different} have other last digits with a memory \
         (at most {largest:.0e})"
    );
}

/// A visitor on an open orbit.
fn visitor() {
    let mu = find("Sun").expect("in the catalogue").mu();
    let (e, lowest) = (1.2, 0.255 * ASTRONOMICAL_UNIT);
    let a = lowest / (e - 1.0);
    let rate = (mu / a.powi(3)).sqrt();
    println!("A visitor with e = 1.2 and a lowest distance of 0.255 AU");
    println!("    days        E         ν      r, AU    km/s");
    for days in [-1000.0, -100.0, -10.0, 0.0, 10.0, 100.0, 1000.0] {
        let eccentric = eccentric_from_mean(rate * days * DAY, e, None);
        let distance = a * (e * eccentric.cosh() - 1.0);
        println!(
            "{days:>8} {eccentric:>8.3} {:>8.2}° {:>9.3} {:>7.2}",
            true_from_eccentric(eccentric, e).to_degrees(),
            distance / ASTRONOMICAL_UNIT,
            (mu * (2.0 / distance + 1.0 / a)).sqrt() / 1e3,
        );
    }
}

fn main() {
    let comet = halley();
    timetable(comet);
    println!(
        "  beyond Neptune, 30.1 AU, for {:.0} % of the time",
        100.0 * share_beyond(comet, 30.1 * ASTRONOMICAL_UNIT)
    );
    println!();
    guesses();
    println!();
    memory(comet);
    println!();
    visitor();
}
