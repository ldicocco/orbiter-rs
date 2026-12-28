// harness: run data
//! Chapter 11: the planets after VSOP87, and how far to trust them.

use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT, MJD_J2000};
use orbiter_core::elements::Orbit;
use orbiter_core::ephemeris::{Ephemeris, Sampled};
use orbiter_core::files::Installation;
use orbiter_core::gravity::StateVector;
use orbiter_core::system::System;
use orbiter_core::vsop87::{Accuracy, Variant, Vsop87};
use orbiter_golden::horizons;

type Failure = Box<dyn std::error::Error>;

/// The path of a body, with the accuracy that its file asks for.
fn theory(
    orbiter: &Installation,
    system: &System,
    name: &str,
) -> Result<Vsop87, Failure> {
    let body = &system.bodies[system.index(name).ok_or("no such body")?];
    let theory = Vsop87::read(orbiter, name, body.orbit.error_limit)?;
    Ok(theory.ok_or("no theory")?)
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;

    println!(
        "{:<8}{:>6}{:>28}{:>24}",
        "", "terms", "error in km, 1900 to 2090", "in arcseconds"
    );
    // ANCHOR: compare
    for name in [
        "Sun", "Mercury", "Venus", "Earth", "Mars", "Jupiter", "Saturn", "Uranus",
        "Neptune",
    ] {
        let theory = theory(&orbiter, &system, name)?;
        print!("{name:<8}{:>6}", theory.len());
        let mut angle: f64 = 0.0;
        for (date, truth) in horizons("centuries", name) {
            let truth = StateVector::from(truth);
            let error = theory.state_at(date).position - truth.position;
            print!("{:>7.0}", error.length() / 1e3);
            angle = angle
                .max((error.length() / truth.position.length()).to_degrees() * 3600.0);
        }
        // The Sun moves around a point close to it, and an angle would mean nothing.
        match name {
            "Sun" => println!("{:>16}", "–"),
            _ => println!("{angle:>16.2}"),
        }
    }
    // ANCHOR_END: compare

    println!("\nThe Earth, with fewer terms:");
    // ANCHOR: limits
    let text = orbiter.read("Config/Earth/Data/Vsop87B.dat")?.text;
    let earth = |limit| {
        let accuracy = Accuracy {
            limit,
            mean_distance: 1.0,
        };
        Vsop87::parse(&text, Variant::B, accuracy)
    };
    let complete = earth(0.0)?;
    for limit in [1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 1e-8] {
        let short = earth(limit)?;
        // The largest error on a thousand days, spread over the twentieth and the
        // twenty-first century.
        let worst = (-500..500)
            .map(|step| MJD_J2000 + 73.0 * f64::from(step))
            .map(|date| {
                let error =
                    short.state_at(date).position - complete.state_at(date).position;
                error.length()
            })
            .fold(0.0, f64::max);
        println!(
            "  limit {limit:.0e}: {:>4} terms, {:>9.1} km",
            short.len(),
            worst / 1e3
        );
    }
    println!("  all {} terms", complete.len());
    // ANCHOR_END: limits

    println!("\nThe curve between two samples of Mercury:");
    let mercury = theory(&orbiter, &system, "Mercury")?;
    for (name, interval) in [
        ("39 s", 39.0),
        ("1 hour", 3600.0),
        ("6 hours", 6.0 * 3600.0),
        ("1 day", DAY),
        ("4 days", 4.0 * DAY),
    ] {
        // ANCHOR: between
        let mut sampled = Sampled::new(&mercury, MJD_J2000, interval);
        let worst = (0..880)
            .map(|step| f64::from(step) * 0.1 * DAY + 0.37 * interval)
            .map(|seconds| {
                let truth = mercury.state_at(MJD_J2000 + seconds / DAY);
                let error = sampled.state_at(seconds).position - truth.position;
                error.length()
            })
            .fold(0.0, f64::max);
        // ANCHOR_END: between
        if worst < 0.01 {
            println!("  {name:<8} less than a centimeter");
        } else {
            println!("  {name:<8}{worst:>14.2} m");
        }
    }

    println!("\nMars, compared with the ellipse of 1 January 2000:");
    // ANCHOR: ellipse
    let mars = theory(&orbiter, &system, "Mars")?;
    let mass = |name| system.index(name).map(|index| system.bodies[index].mass);
    let mu = GRAVITATIONAL_CONSTANT
        * (mass("Sun").ok_or("no Sun")? + mass("Mars").ok_or("no Mars")?);
    let ellipse = Orbit::from_state(mars.state_at(MJD_J2000), mu);
    for years in [1, 2, 5, 10, 25] {
        let days = 365.25 * f64::from(years);
        let truth = mars.state_at(MJD_J2000 + days).position;
        let error = ellipse.state_at(days * DAY).position - truth;
        println!("  after {years:>2} years: {:>8.0} km", error.length() / 1e3);
    }
    // ANCHOR_END: ellipse
    Ok(())
}
