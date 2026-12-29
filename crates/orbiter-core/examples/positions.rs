//! Where the planets, the moons and the ships of a scenario are.
//!
//! ```sh
//! cargo run --release -p orbiter-core --example positions -- FOLDER [DATE | SCENARIO]
//! ```
//!
//! `FOLDER` is an installation of Orbiter, or `data` after `tools/upstream.py fetch` and
//! `data`. The date is written as `2026-12-28`, the scenario as `Scenarios/Mir.scn`, seen
//! from the folder. Without them, the program takes this moment.

use std::error::Error;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use orbiter_core::almanac::Almanac;
use orbiter_core::config::Config;
use orbiter_core::constants::{ASTRONOMICAL_UNIT, DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::dates::{Date, unix_to_utc, utc_to_tt};
use orbiter_core::elements::Orbit;
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::gravity::StateVector;
use orbiter_core::scenario::{Relative, Scenario, Whereabouts};
use orbiter_core::system::{CelestialBody, System};

/// Midnight of a day such as `2026-12-28`, as a Modified Julian Date.
fn midnight(text: &str) -> Result<f64, Box<dyn Error>> {
    let parts: Vec<i32> = text.split('-').map(str::parse).collect::<Result<_, _>>()?;
    match parts[..] {
        [year, month @ 1..=12, day @ 1..=31] => Ok(Date::new(year, month, day).mjd()),
        _ => Err(format!("{text} is not a date such as 2026-12-28").into()),
    }
}

/// This moment, in the time scale of the planets.
fn now() -> Result<f64, Box<dyn Error>> {
    let since_1970 = SystemTime::now().duration_since(UNIX_EPOCH)?;
    Ok(utc_to_tt(unix_to_utc(since_1970.as_secs_f64())))
}

/// A line about a planet or a moon, seen from the body that it goes around.
fn print_body(body: &CelestialBody, parent: &CelestialBody, state: StateVector) {
    let Place {
        longitude,
        latitude,
        radius,
    } = state.position.into();
    // Moons are close to their planets, planets are far from the Sun.
    let distance = if body.parent == Some(0) {
        format!("{:.6} AU", radius / ASTRONOMICAL_UNIT)
    } else {
        format!("{:.0} km", radius / 1e3)
    };
    println!(
        "{:<11}{:<9}{distance:>14}{:>10.3}{:>9.3}{:>10.3}",
        body.name,
        parent.name,
        longitude.to_degrees().rem_euclid(360.0),
        latitude.to_degrees(),
        state.velocity.length() / 1e3,
    );
}

/// An angle as on a map, such as `4.11° S`.
fn on_map(angle: f64, [positive, negative]: [char; 2]) -> String {
    let side = if angle < 0.0 { negative } else { positive };
    format!("{:.2}° {side}", angle.to_degrees().abs())
}

/// A line about a ship in space near a body.
fn print_ship(name: &str, body: &CelestialBody, relative: Relative, date: f64) {
    let mu = GRAVITATIONAL_CONSTANT * body.mass;
    let state = match relative {
        Relative::State(state) => state,
        Relative::Orbit(orbit) => {
            Orbit::new(orbit.elements, mu).state_at((date - orbit.epoch) * DAY)
        }
    };
    let below: Place = (body.spin.attitude_at(date).inverse() * state.position).into();
    print!(
        "{name:<14}{:.1} km above {}, at {} {}, {:.3} km/s",
        (below.radius - body.radius) / 1e3,
        body.name,
        on_map(below.latitude, ['N', 'S']),
        on_map(below.longitude, ['E', 'W']),
        state.velocity.length() / 1e3,
    );
    match Orbit::from_state(state, mu).period() {
        Some(period) => println!(", once around in {:.1} minutes", period / 60.0),
        None => println!(", on the way out"),
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args().skip(1);
    let folder = arguments
        .next()
        .ok_or("which folder has Orbiter's files?")?;
    let orbiter = Installation::new(folder);
    let (date, scenario) = match arguments.next() {
        None => (now()?, Scenario::default()),
        Some(path) if path.ends_with(".scn") => {
            let file = orbiter.read(&path)?;
            let scenario = Scenario::from_config(&Config::parse(&file.text))
                .map_err(|mistake| file.wrong(mistake))?;
            (scenario.date.map_or_else(now, Ok)?, scenario)
        }
        Some(day) => (midnight(&day)?, Scenario::default()),
    };

    let system = System::read(&orbiter, scenario.system.as_deref().unwrap_or("Sol"))?;
    let almanac = Almanac::read(&orbiter, &system)?;
    let states = almanac.states_at(date);

    println!("{}, MJD {date:.5}\n", Date::from_mjd(date));
    println!(
        "{:<11}{:<9}{:>14}{:>10}{:>9}{:>10}",
        "body", "around", "distance", "longitude", "latitude", "km/s"
    );
    for (body, state) in system.bodies.iter().zip(&states) {
        if let Some(parent) = body.parent {
            print_body(body, &system.bodies[parent], *state - states[parent]);
        }
    }

    if !scenario.ships.is_empty() {
        println!();
    }
    for ship in &scenario.ships {
        let name = &ship.name;
        match &ship.place {
            Whereabouts::Unknown => println!("{name:<14}somewhere"),
            Whereabouts::Landed { body, .. } => {
                println!("{name:<14}on the ground of {body}")
            }
            Whereabouts::Orbiting {
                body,
                relative: None,
            } => println!("{name:<14}near {body}, attached to another ship"),
            Whereabouts::Orbiting {
                body,
                relative: Some(relative),
            } => {
                let index = system.index(body).ok_or(format!("no body {body}"))?;
                print_ship(name, &system.bodies[index], *relative, date);
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
