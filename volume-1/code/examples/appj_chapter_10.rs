// harness: run data
//! Appendix J: answers to the exercises of Chapter 10.

use std::f64::consts::{PI, TAU};

use orbiter_core::config::{Config, Item};
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::elements::Orbit;
use orbiter_core::files::Installation;
use orbiter_core::scenario::{Relative, Scenario, Whereabouts};
use orbiter_core::system::{CelestialBody, System};

// ANCHOR: unknown
/// The items whose keys are not in the list.
fn unknown<'a>(config: &Config<'a>, known: &[&str]) -> Vec<Item<'a>> {
    config
        .items()
        .filter(|item| !known.iter().any(|key| item.is(key)))
        .collect()
}
// ANCHOR_END: unknown

/// The mass of a cubic meter, on average.
fn density(body: &CelestialBody) -> f64 {
    body.mass / (4.0 / 3.0 * PI * body.radius.powi(3))
}

// ANCHOR: synchronous
/// The radius of the circular orbit whose period is `period`.
fn radius_for(period: f64, mu: f64) -> f64 {
    (mu * (period / TAU).powi(2)).cbrt()
}
// ANCHOR_END: synchronous

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    println!("Exercise 1");
    for value in ["6371 km", "6.371.000", "1.4D3", "-.5e-1x", ",5", "+-2"] {
        let text = format!("Size = {value}");
        match Config::parse(&text).number("Size") {
            Ok(Some(number)) => println!("  {value:<10} {number}"),
            Ok(None) => println!("  {value:<10} nothing"),
            Err(mistake) => println!("  {value:<10} {mistake}"),
        }
    }

    println!("Exercise 2");
    let config = Config::parse("Name = Vesta\nMass = 2.59e20\nObliqity = 0.5\n");
    for item in unknown(&config, &["Name", "Mass", "Size", "Obliquity"]) {
        println!("  line {}: what is `{}`?", item.line.number, item.key);
    }

    println!("Exercise 3");
    let system = System::read(&orbiter, "Sol")?;
    let mut bodies: Vec<_> = system.bodies.iter().collect();
    bodies.sort_by(|a, b| density(a).total_cmp(&density(b)));
    let ends = bodies
        .iter()
        .take(3)
        .chain(bodies.iter().rev().take(3).rev());
    for body in ends {
        println!("  {:<10}{:6.0} kg/m³", body.name, density(body));
    }

    println!("Exercise 4");
    let jupiter = &system.bodies[system.index("Jupiter").ok_or("no Jupiter")?];
    for period in [jupiter.spin.period, 35_729.685] {
        let radius = radius_for(period, GRAVITATIONAL_CONSTANT * jupiter.mass);
        println!(
            "  a day of {:5.2} h: {:7.0} km above the clouds",
            period / 3600.0,
            (radius - jupiter.radius) / 1e3
        );
    }

    println!("Exercise 5");
    let file = orbiter.read("Scenarios/Demo/Today.scn")?;
    let scenario = Scenario::from_config(&Config::parse(&file.text))
        .map_err(|mistake| file.wrong(mistake))?;
    for ship in &scenario.ships {
        let Whereabouts::Orbiting {
            body,
            relative: Some(Relative::Orbit(orbit)),
        } = &ship.place
        else {
            continue;
        };
        let body = &system.bodies[system.index(body).ok_or("no such body")?];
        let a = orbit.elements.semi_major_axis;
        let orbit = Orbit::new(orbit.elements, GRAVITATIONAL_CONSTANT * body.mass);
        let period = orbit.period().ok_or("it does not come back")?;
        println!(
            "  {:<9}{:6.0} km above {:<6}{:6.1} minutes",
            ship.name,
            (a - body.radius) / 1e3,
            body.name,
            period / 60.0
        );
    }
    Ok(())
}
