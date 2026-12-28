// harness: run data
//! Appendix J: answers to the exercises of Chapter 12.

use std::f64::consts::PI;

use orbiter_core::almanac::{Almanac, MeanOrbit};
use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::dates::{Date, tt_to_utc};
use orbiter_core::e15::E15;
use orbiter_core::ephemeris::{Ephemeris, Sampled};
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::gravity::{StateVector, pull};
use orbiter_core::system::System;
use orbiter_core::vsop87::Vsop87;
use orbiter_golden::horizons;

type Failure = Box<dyn std::error::Error>;

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let almanac = Almanac::read(&orbiter, &system)?;
    let find = |name: &str| system.index(name).ok_or("no such body");
    let today = Date::new(2026, 12, 28).mjd();

    println!("Exercise 1: the periods of the largest terms");
    // ANCHOR: periods
    // D, l', l and F, in degrees per day.
    let rates = [12.190_749, 0.985_600, 13.064_993, 13.229_350];
    for multiples in [[0, 0, 1, 0], [2, 0, -1, 0], [2, 0, 0, 0], [0, 1, 0, 0]] {
        let rate: f64 = multiples
            .iter()
            .zip(rates)
            .map(|(&n, rate)| f64::from(n) * rate)
            .sum();
        println!("  {multiples:?}: {:.2} days", 360.0 / rate);
    }
    // ANCHOR_END: periods

    println!("\nExercise 2: the pull of the Sun, in parts of the planet's");
    // ANCHOR: sun
    let states = almanac.states_at(today);
    let pull_by = |moon: usize, by: usize| {
        let mu = GRAVITATIONAL_CONSTANT * system.bodies[by].mass;
        pull(states[by].position - states[moon].position, mu).length()
    };
    let mut moons: Vec<_> = system
        .bodies
        .iter()
        .enumerate()
        .filter_map(|(moon, body)| Some((moon, body.parent.filter(|&p| p != 0)?)))
        .map(|(moon, planet)| (pull_by(moon, 0) / pull_by(moon, planet), moon))
        .collect();
    moons.sort_by(|(a, _), (b, _)| b.total_cmp(a));
    for (ratio, moon) in &moons[..4] {
        println!("  {:<9}{ratio:.5}", system.bodies[*moon].name);
    }
    // ANCHOR_END: sun

    println!("\nExercise 3: the next full moon");
    // ANCHOR: full
    let [sun, earth, moon] = [find("Sun")?, find("Earth")?, find("Moon")?];
    // How far the Moon is ahead of the point opposite the Sun, between -180° and 180°.
    let ahead = |date: f64| {
        let states = almanac.states_at(date);
        let longitude = |body: usize| {
            Place::from(states[body].position - states[earth].position).longitude
        };
        (longitude(moon) - longitude(sun)).rem_euclid(2.0 * PI) - PI
    };
    // The first day on which the Moon passes this point, then halving.
    let (mut before, mut after) = (0..30)
        .map(|day| (today + f64::from(day), today + f64::from(day) + 1.0))
        .find(|&(a, b)| ahead(a) < 0.0 && (0.0..1.0).contains(&ahead(b)))
        .ok_or("no full moon")?;
    while after - before > 1e-6 {
        let middle = before.midpoint(after);
        if ahead(middle) < 0.0 {
            before = middle;
        } else {
            after = middle;
        }
    }
    println!("  {} UTC", Date::from_mjd(tt_to_utc(before)));
    // ANCHOR_END: full

    println!("\nExercise 4: Jupiter without moons");
    // ANCHOR: alone
    let start = Date::new(2000, 1, 1).mjd();
    // The planets are slow. One sample per day is enough, and saves nearly all of the time.
    let planet = |name| {
        let theory = Vsop87::read(&orbiter, name, None)?.ok_or("no theory")?;
        Ok::<_, Failure>(Sampled::new(theory, start, DAY))
    };
    let [mut earth, mut jupiter] = [planet("Earth")?, planet("Jupiter")?];
    let moons = ["Io", "Europa", "Ganymede", "Callisto"]
        .into_iter()
        .filter_map(|name| E15::read(&orbiter, name).transpose())
        .collect::<Result<Vec<_>, _>>()?;
    let radius = system.bodies[find("Jupiter")?].radius;
    let mut last = 0.0;
    for hour in 0..35 * 365 * 24 {
        let hours = f64::from(hour);
        let seconds = hours * 3600.0;
        let sight = jupiter.state_at(seconds) - earth.state_at(seconds);
        let sight = sight.position.normalize();
        let date = start + hours / 24.0;
        let alone = moons.iter().all(|moon| {
            let place = moon.state_at(date).position;
            place.reject_from_normalized(sight).length() < radius
        });
        if alone && date > last + 1.0 {
            println!("  {}", Date::from_mjd(date));
        }
        if alone {
            last = date;
        }
    }
    // ANCHOR_END: alone

    println!("\nExercise 5: a better orbit for Ariel");
    // ANCHOR: ariel
    let [ariel, uranus] = [find("Ariel")?, find("Uranus")?];
    let mass = system.bodies[ariel].mass + system.bodies[uranus].mass;
    let source = system.bodies[ariel].orbit.elements.ok_or("no elements")?;
    let errors = |semi_major_axis: f64| {
        let mut source = source;
        source.elements.semi_major_axis = semi_major_axis;
        let orbit = MeanOrbit::new(&source, mass);
        horizons("from_2010", "Ariel")
            .into_iter()
            .map(|(date, truth)| {
                let error = orbit.state_at(date) - StateVector::from(truth);
                error.position.length() / 1e3
            })
            .collect::<Vec<_>>()
    };
    let old = source.elements.semi_major_axis;
    let period =
        |a: f64| 2.0 * PI * (a.powi(3) / (GRAVITATIONAL_CONSTANT * mass)).sqrt();
    // The measured period, and Kepler's third law.
    let new = old * (2.520_379 * DAY / period(old)).powf(2.0 / 3.0);
    for a in [old, new] {
        let errors = errors(a)
            .iter()
            .map(|km| format!("{km:>8.0}"))
            .collect::<String>();
        println!("  a = {:.1} km: {errors} km", a / 1e3);
    }
    // ANCHOR_END: ariel
    Ok(())
}
