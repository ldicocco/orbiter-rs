// harness: run data
//! Chapter 12: the Moon, the moons of Jupiter as Galileo saw them, and how far to trust all
//! moons.

use std::f64::consts::PI;

use orbiter_core::almanac::Almanac;
use orbiter_core::config::Mistake;
use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT, MJD_J2000, SPEED_OF_LIGHT};
use orbiter_core::dates::Date;
use orbiter_core::elements::Orbit;
use orbiter_core::elp82::Elp82;
use orbiter_core::ephemeris::Ephemeris;
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::{StateVector, pull};
use orbiter_core::system::System;
use orbiter_core::table::Table;
use orbiter_golden::horizons;

type Failure = Box<dyn std::error::Error>;

/// The day of a date, without its time.
fn day(date: f64) -> String {
    let Date {
        year, month, day, ..
    } = Date::from_mjd(date);
    format!("{year}-{month:02}-{day:02}")
}

/// The angle between two lines, not directions: between 0 and 90 degrees.
fn between_lines(a: f64, b: f64) -> f64 {
    let angle = (a - b).rem_euclid(PI);
    angle.min(PI - angle)
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    // ANCHOR: almanac
    let system = System::read(&orbiter, "Sol")?;
    let almanac = Almanac::read(&orbiter, &system)?;
    let find = |name: &str| system.index(name).ok_or("no such body");
    let mu = |index: usize| GRAVITATIONAL_CONSTANT * system.bodies[index].mass;

    let [sun, earth, moon] = [find("Sun")?, find("Earth")?, find("Moon")?];
    let states = almanac.states_at(MJD_J2000);
    // ANCHOR_END: almanac

    println!("Accelerations on 1 January 2000, in millimeters per second squared:");
    // ANCHOR: pulls
    let pull_on = |body: usize, by: usize| {
        pull(states[by].position - states[body].position, mu(by)) * 1e3
    };
    let by_earth = pull_on(moon, earth);
    let by_sun = pull_on(moon, sun);
    let difference = by_sun - pull_on(earth, sun);
    println!("  the Moon by the Earth     {:.3}", by_earth.length());
    println!("  the Moon by the Sun       {:.3}", by_sun.length());
    println!(
        "  the Earth by the Sun      {:.3}",
        pull_on(earth, sun).length()
    );
    println!("  the difference of those   {:.3}", difference.length());
    // ANCHOR_END: pulls

    println!("\nThe Moon's ellipse of the moment:");
    println!(
        "  date         Sun–perigee line   eccentricity   perigee of this ellipse"
    );
    // ANCHOR: evection
    let theory = Elp82::read(&orbiter, Some(1e-6))?;
    let both = mu(earth) + mu(moon);
    let start = Date::new(2026, 1, 1).mjd();
    for step in 0..12 {
        let date = start + 27.55 * f64::from(step);
        let orbit = Orbit::from_state(theory.state_at(date), both);
        let states = almanac.states_at(date);
        let to_sun = Place::from(states[sun].position - states[earth].position);
        let angle = between_lines(to_sun.longitude, orbit.elements.periapsis);
        println!(
            "  {}{:>14.0}°{:>16.4}{:>18.0} km",
            day(date),
            angle.to_degrees(),
            orbit.elements.eccentricity,
            orbit.periapsis_distance() / 1e3,
        );
    }
    // ANCHOR_END: evection

    println!("\nThe seven largest oscillations of the Moon's longitude:");
    // ANCHOR: terms
    let text = orbiter.read("Config/Moon/Data/ELP82.dat")?.text;
    let mut table = Table::new(&text);
    let count: usize = table.number()?;
    let mut terms = (0..count)
        .map(|_| Ok((table.numbers::<4>()?, table.numbers::<7>()?[0])))
        .collect::<Result<Vec<_>, Mistake>>()?;
    terms.sort_by(|(_, a), (_, b)| b.abs().total_cmp(&a.abs()));
    println!("      D   l'   l   F");
    for (multiples, size) in &terms[..7] {
        let multiples = multiples.map(|n| format!("{n:>4}")).concat();
        println!("  {multiples}   {:>7.3}°", size / 3600.0);
    }
    // ANCHOR_END: terms
    println!(
        "  {} of {} terms are used",
        theory.len(),
        Elp82::read(&orbiter, Some(0.0))?.len()
    );

    // ANCHOR: extremes
    let distances = (0..24 * 3653)
        .map(|hour| MJD_J2000 + 7305.0 + f64::from(hour) / 24.0)
        .map(|date| (theory.state_at(date).position.length() / 1e3, date));
    let (near, far) =
        distances.fold(((f64::INFINITY, 0.0), (0.0, 0.0)), |(near, far), now| {
            (
                if now.0 < near.0 { now } else { near },
                if now.0 > far.0 { now } else { far },
            )
        });
    println!("\nThe Moon in the years 2020 to 2029:");
    for (name, (distance, date)) in [("nearest", near), ("farthest", far)] {
        println!("  {name:<8} {distance:>7.0} km on {}", day(date));
    }
    // ANCHOR_END: extremes

    println!("\nJupiter in January 1610, at 17:00 in Greenwich; east is on the left:");
    // ANCHOR: notebook
    let jupiter = find("Jupiter")?;
    let names = ["Io", "Europa", "Ganymede", "Callisto"];
    for evening in 7..=13 {
        let date = Date::new(1610, 1, evening).at(17, 0, 0).mjd();
        let here = almanac.states_at(date)[earth].position;
        // We see everything as it was when the light left.
        let mut age = 0.0;
        let mut then = Vec::new();
        for _ in 0..3 {
            then = almanac.states_at(date - age / DAY);
            age = (then[jupiter].position - here).length() / SPEED_OF_LIGHT;
        }
        let sight = then[jupiter].position - here;
        let east = DVec3::new(-sight.z, 0.0, sight.x).normalize();
        let mut line = [' '; 57];
        line[28] = 'O';
        for name in names {
            let offset = then[find(name)?].position - then[jupiter].position;
            let radii = offset.dot(east) / system.bodies[jupiter].radius;
            let column = 28 - radii.round() as i32;
            // Closer than one radius, the moon is in front of Jupiter or behind it.
            if radii.abs() > 1.0 {
                let place = &mut line[column as usize];
                // Two moons in one place looked like one star.
                *place = match (*place, name.chars().next()) {
                    (' ', Some(initial)) => initial,
                    _ => '*',
                };
            }
        }
        println!("  {evening:>2} |{}|", line.iter().collect::<String>());
    }
    // ANCHOR_END: notebook

    println!("\nLongitudes around Jupiter, and Laplace's sum:");
    println!("  date              Io   Europa  Ganymede  l1 - 3 l2 + 2 l3");
    // ANCHOR: laplace
    for year in [1610, 1800, 2000, 2026, 2200] {
        let date = Date::new(year, 1, 1).mjd();
        let states = almanac.states_at(date);
        let longitude = |name| {
            let place = states[find(name)?].position - states[jupiter].position;
            Ok::<_, Failure>(
                Place::from(place).longitude.to_degrees().rem_euclid(360.0),
            )
        };
        let [io, europa, ganymede] = [
            longitude("Io")?,
            longitude("Europa")?,
            longitude("Ganymede")?,
        ];
        let sum = (io - 3.0 * europa + 2.0 * ganymede).rem_euclid(360.0);
        println!("  {year}-01-01{io:>9.0}°{europa:>8.0}°{ganymede:>9.0}°{sum:>13.0}°");
    }
    // ANCHOR_END: laplace

    println!("\nErrors in km, on four dates between 1900 and 2090:");
    // ANCHOR: compare
    let error = |name: &str, date: f64, truth: [f64; 6]| {
        let index = find(name)?;
        let parent = system.bodies[index].parent.ok_or("no parent")?;
        let states = almanac.states_at(date);
        let ours = states[index] - states[parent];
        let truth = StateVector::from(truth);
        Ok::<_, Failure>((ours.position - truth.position).length() / 1e3)
    };
    for name in [
        "Moon",
        "Io",
        "Europa",
        "Ganymede",
        "Callisto",
        "Mimas",
        "Enceladus",
        "Tethys",
        "Dione",
        "Rhea",
        "Titan",
        "Iapetus",
        "Phobos",
        "Deimos",
        "Proteus",
        "Nereid",
    ] {
        print!("  {name:<10}");
        for (date, truth) in horizons("centuries", name) {
            print!("{:>9.0}", error(name, date, truth)?);
        }
        println!();
    }
    // ANCHOR_END: compare

    println!("\nErrors of the other mean orbits, on 1 January of 2010, 2011 and 2012:");
    // ANCHOR: mean
    for name in [
        "Miranda", "Ariel", "Umbriel", "Titania", "Oberon", "Triton", "Hyperion",
    ] {
        print!("  {name:<10}");
        for (date, truth) in horizons("from_2010", name) {
            print!("{:>9.0}", error(name, date, truth)?);
        }
        let body = &system.bodies[find(name)?];
        let elements = body.orbit.elements.as_ref().ok_or("no elements")?;
        let parent = body.parent.ok_or("no parent")?;
        let orbit = Orbit::new(elements.elements, mu(parent) + mu(find(name)?));
        let period = orbit.period().ok_or("an open orbit")?;
        println!("   period {:.4} days", period / DAY);
    }
    // ANCHOR_END: mean
    Ok(())
}
