// harness: run data
//! Appendix J: answers to the exercises of Chapter 11.

use std::f64::consts::TAU;

use orbiter_core::constants::{ASTRONOMICAL_UNIT, DAY, MJD_J2000, SPEED_OF_LIGHT};
use orbiter_core::dates::Date;
use orbiter_core::ephemeris::{Ephemeris, Sampled};
use orbiter_core::files::Installation;
use orbiter_core::vsop87::Vsop87;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let planet = |name| Vsop87::read(&orbiter, name, Some(1e-7));
    let earth = planet("Earth")?.ok_or("no theory of the Earth")?;
    let mars = planet("Mars")?.ok_or("no theory of Mars")?;

    println!("Exercise 1");
    for rate in [6283.0758, 12566.1517, 5753.3849, 7860.4194, 77713.7715] {
        println!("  {rate:>10.4}: {:>7.2} days", TAU / rate * 365_250.0);
    }

    println!("Exercise 2");
    // ANCHOR: slope
    for hours in [240.0, 24.0, 2.4] {
        let days = hours / 24.0;
        let [before, after] =
            [-days, days].map(|shift| earth.state_at(MJD_J2000 + shift).position);
        let slope = (after - before) / (2.0 * days * DAY);
        let error = slope.distance(earth.state_at(MJD_J2000).velocity);
        println!("  {hours:>5} hours before and after: {error:>9.5} m/s");
    }
    // ANCHOR_END: slope

    println!("Exercise 3");
    let rate = TAU / (365.25 * DAY);
    let interval = (384.0 / (rate.powi(4) * ASTRONOMICAL_UNIT)).powf(0.25);
    println!("  one meter after {:.1} hours", interval / 3600.0);
    let mut sampled = Sampled::new(&earth, MJD_J2000, interval);
    let middle = 0.5 * interval;
    let error = sampled.state_at(middle).position
        - earth.state_at(MJD_J2000 + middle / DAY).position;
    println!("  in the middle: {:.2} m", error.length());

    println!("Exercise 4");
    // ANCHOR: light
    let now = Date::new(2026, 12, 28).at(12, 0, 0).mjd();
    let here = earth.state_at(now).position;
    let mut delay = 0.0;
    for _ in 0..4 {
        let there = mars.state_at(now - delay / DAY).position;
        delay = there.distance(here) / SPEED_OF_LIGHT;
        println!("  the light is {delay:.4} seconds old");
    }
    // ANCHOR_END: light
    let seen = mars.state_at(now - delay / DAY).position;
    let moved = seen.distance(mars.state_at(now).position);
    println!("  since then, Mars has moved {:.0} km", moved / 1e3);

    println!("Exercise 5");
    // ANCHOR: closest
    let distance = |date| {
        mars.state_at(date)
            .position
            .distance(earth.state_at(date).position)
    };
    let hours = (0..780 * 24).map(|hour| now + f64::from(hour) / 24.0);
    let closest = hours
        .min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
        .ok_or("no hours")?;
    // ANCHOR_END: closest
    println!(
        "  {}: {:.1} million km",
        Date::from_mjd(closest),
        distance(closest) / 1e9
    );
    Ok(())
}
