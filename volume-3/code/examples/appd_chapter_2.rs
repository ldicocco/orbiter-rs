// harness: run
//! Appendix D: the numbers in the answers to the exercises of Chapter 2.

use std::f64::consts::TAU;

use orbiter_core::atmosphere::{Daylight, MARS_2006, US_STANDARD_1976};
use orbiter_core::bodies::{Body, find};
use orbiter_core::constants::{DAY, MJD_J2000};
use orbiter_core::jacchia::JacchiaGill;

// ANCHOR: bisect
/// Where the density of the standard atmosphere has fallen to a part of that on the
/// ground.
fn altitude_with(part: f64) -> f64 {
    let ground = US_STANDARD_1976.at(0.0).density;
    let [mut low, mut high] = [0.0, 86e3];
    while high - low > 1.0 {
        let middle = (low + high) / 2.0;
        if US_STANDARD_1976.at(middle).density > part * ground {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}
// ANCHOR_END: bisect

// ANCHOR: year
/// The mean density of a year over the equator: 24 hours on each of 36 days.
fn mean_of_a_year(model: JacchiaGill, altitude: f64) -> f64 {
    let days = (0..36).map(|day| f64::from(day) / 36.0);
    let moments = days.flat_map(|part| {
        (0..24).map(move |hour| Daylight {
            date: MJD_J2000 + part * 365.25,
            // The Sun wanders between the tropics. The year begins 10 days after winter.
            sun: [
                f64::from(hour) / 24.0 * TAU,
                -(23.44f64.to_radians()) * (TAU * (part + 10.0 / 365.25)).cos(),
            ],
        })
    });
    let sum: f64 = moments
        .map(|daylight| model.at(altitude, [0.0; 2], &daylight).density)
        .sum();
    sum / (36.0 * 24.0)
}
// ANCHOR_END: year

/// How many meters a circular orbit sinks in a day.
fn sinks(body: &Body, altitude: f64, density: f64, drag_area_per_mass: f64) -> f64 {
    density * drag_area_per_mass * (body.mu() * (body.radius + altitude)).sqrt() * DAY
}

fn main() {
    println!("Exercise 1");
    let pressure = 101_325.0 * f64::powf(255.65 / 288.15, 9.806_65 / (287.05 * 0.0065));
    println!("  {pressure:.0} Pa");

    println!("Exercise 2");
    for part in [0.5, 0.1, 0.01] {
        println!("  {part:<5}{:>6.1} km", altitude_with(part) / 1e3);
    }

    println!("Exercise 3");
    let earth = find("Earth").expect("a body of the catalogue");
    let radius = earth.radius + 400e3;
    let speed = (earth.mu() / radius).sqrt();
    let station = 2.2 * 1000.0 / 420e3;
    for solar_flux in [70.0, 140.0, 250.0] {
        let model = JacchiaGill {
            solar_flux,
            ..JacchiaGill::ORIGINAL
        };
        let lost = sinks(earth, 400e3, mean_of_a_year(model, 400e3), station) * 365.25;
        // Half a meter per second for each kilometer, about.
        let change = speed / (2.0 * radius) * lost;
        let propellant = 420e3 * change / 3000.0;
        println!(
            "  flux {solar_flux}: {:.1} km, {change:.1} m/s, {:.1} t in a year",
            lost / 1e3,
            propellant / 1e3
        );
    }

    println!("Exercise 4");
    let repaired = JacchiaGill {
        repaired: true,
        ..JacchiaGill::ORIGINAL
    };
    for km in [200.0, 400.0, 600.0, 1000.0] {
        let [ours, theirs] = [repaired, JacchiaGill::ORIGINAL]
            .map(|model| mean_of_a_year(model, km * 1e3));
        println!("  {km:>5} km  {:+.0} %", (ours / theirs - 1.0) * 100.0);
    }

    println!("Exercise 5");
    for km in [80.0, 100.0, 120.0, 140.0] {
        let pressure = 0.5 * MARS_2006.at(km * 1e3).density * f64::powi(4.8e3, 2);
        println!(
            "  {km:>4} km{pressure:>9.4} Pa{:>9.4} m/s²",
            pressure * 0.05
        );
    }
}
