// harness: run kernel
//! Chapter 12: how often one must ask a kernel, if a cubic curve connects the answers.

use std::path::Path;
use std::sync::Arc;

use orbiter_core::config::Config;
use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::dates::Date;
use orbiter_core::ephemeris::between;
use orbiter_core::files::Installation;
use orbiter_core::spice::{self, Kernels};
use orbiter_core::system::System;

type Failure = Box<dyn std::error::Error>;

// ANCHOR: error
/// The largest error of the curve in meters, after 400 intervals of so many seconds. It is
/// the largest in the middle between two answers.
fn error(path: &spice::Path, start: f64, interval: f64) -> Result<f64, Failure> {
    let at = |seconds: f64| path.state_at(start + seconds / DAY).ok_or("outside");
    let mut worst = 0.0f64;
    for number in 0..400 {
        let seconds = interval * f64::from(number);
        let ends = [at(seconds)?, at(seconds + interval)?];
        let curve = between(ends, interval, 0.5);
        let truth = at(seconds + interval / 2.0)?;
        worst = worst.max((curve.position - truth.position).length());
    }
    Ok(worst)
}
// ANCHOR_END: error

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let add_on = Path::new(&folder).join("Add-ons/SPICE");
    let orbiter = Installation::new(folder).with_add_ons([add_on]);
    let system = System::read(&orbiter, "Sol")?;
    let kernels = Kernels::read(&orbiter, &system)?.ok_or("no kernel")?;
    let kernels = Arc::new(kernels);
    let path = |name: &str, origin: &str| {
        let [body, origin] = [name, origin].map(spice::number_of);
        let body = body.ok_or("a body without a number")?;
        let path = spice::Path::new(&kernels, body, origin.ok_or("no origin")?);
        path.ok_or("a body without a path")
    };
    let interval = |name: &str| {
        let file = orbiter.read(&format!("Config/{name}.cfg"))?;
        let config = Config::parse(&file.text);
        config
            .number("Interval")?
            .ok_or("no interval")
            .map_err(Failure::from)
    };
    let start = Date::new(2026, 12, 29).mjd();
    println!("            interval     error    half a meter, on");
    println!("                 (s)       (m)      a circle (s)");
    let mut too_large = 0;
    for body in &system.bodies {
        let [name, origin] = body.orbit.target.as_ref().ok_or("no names")?;
        let path = path(name, origin)?;
        let interval = interval(&body.name)?;
        let worst = error(&path, start, interval)?;
        too_large += u32::from(worst > 0.5);
        print!("{:<10}{interval:>10}{worst:>10.2}", body.name);
        if let Some(parent) = body.parent {
            // ANCHOR: rule
            // On a circle, with the radius that the body has now.
            let radius = path.state_at(start).ok_or("outside")?.position.length();
            let mu = GRAVITATIONAL_CONSTANT * (body.mass + system.bodies[parent].mass);
            let rate = (mu / radius.powi(3)).sqrt();
            let allowed = (384.0 * 0.5 / radius).powf(0.25) / rate;
            // ANCHOR_END: rule
            print!("{allowed:>18.0}");
        }
        println!();
    }
    println!(
        "{too_large} of {} are above half a meter",
        system.bodies.len()
    );

    println!("\nWith the same intervals, in meters:");
    println!("              of the   of the barycenter    the planet is so far");
    println!("              planet     with the moons     from the barycenter");
    // ANCHOR: barycenters
    for name in ["Mars", "Jupiter", "Saturn", "Uranus", "Neptune"] {
        let middle = format!("{name} barycenter");
        let [planet, center] = [path(name, "Sun")?, path(&middle, "Sun")?];
        let interval = interval(name)?;
        let [planet, center] = [
            error(&planet, start, interval)?,
            error(&center, start, interval)?,
        ];
        let between = path(name, &middle)?;
        let farthest = (0..2000)
            .filter_map(|hour| between.state_at(start + f64::from(hour) / 24.0))
            .map(|state| state.position.length())
            .fold(0.0, f64::max);
        println!("{name:<10}{planet:>10.3}{center:>18.3}{farthest:>22.2}");
    }
    // ANCHOR_END: barycenters
    Ok(())
}
