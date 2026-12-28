// harness: run data
//! How the bulge of the Earth turns orbits, and what satellites make of it.
//!
//! Run with: `cargo run -p volume-1 --example ch15_nodes`

use std::f64::consts::TAU;

use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::dates::Date;
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::{StateVector, pull};
use orbiter_core::harmonics::Harmonics;
use orbiter_core::integrators::{Method, falling};
use orbiter_core::system::{CelestialBody, System};

type Failure = Box<dyn std::error::Error>;

/// The numbers of the comment in `Earth.cfg`, which the original used before EGM96.
const RINGS: [f64; 3] = [1082.6269e-6, -2.51e-6, -1.60e-6];
const EQUATOR: f64 = 6.378_137e6;

/// The Earth, with one of several fields.
struct Earth<'a> {
    body: &'a CelestialBody,
    mu: f64,
    field: Option<Harmonics>,
    /// The date at which a flight begins.
    date: f64,
}

impl Earth<'_> {
    // ANCHOR: step
    /// One step of a ship, `time` seconds after the start.
    fn step(&self, ship: StateVector, time: f64, step: f64) -> StateVector {
        let rate = falling(|part, position| {
            let ball = pull(-position, self.mu);
            let Some(field) = &self.field else {
                return ball;
            };
            // The lumps turn with the Earth.
            let date = self.date + (time + part) / DAY;
            let axes = self.body.spin.attitude_at(date);
            let (_, lumps) = field.sum(axes.inverse() * position);
            ball + axes * lumps
        });
        Method::Rk8.step(ship, step, rate)
    }
    // ANCHOR_END: step

    /// Flies for some days. Elements are those on the equator at the start.
    fn fly(&self, start: Elements, days: f64, step: f64) -> Elements {
        let equator = self.body.spin.equator_at(self.date).rotation();
        let start = equator * Orbit::new(start, self.mu).state_at(0.0);
        let count = (days * DAY / step) as u32;
        let end = (0..count).fold(start, |ship, number| {
            self.step(ship, f64::from(number) * step, step)
        });
        Orbit::from_state(equator.inverse() * end, self.mu).elements
    }
}

// ANCHOR: formulas
/// How fast the node and the periapsis move because of J₂, in radians per second.
fn drift(mu: f64, orbit: &Elements) -> [f64; 2] {
    let p = orbit.semi_major_axis * (1.0 - orbit.eccentricity.powi(2));
    let motion = (mu / orbit.semi_major_axis.powi(3)).sqrt();
    let size = 1.5 * RINGS[0] * (EQUATOR / p).powi(2) * motion;
    let cos = orbit.inclination.cos();
    [-size * cos, size * (2.5 * cos * cos - 0.5)]
}
// ANCHOR_END: formulas

/// An angle in degrees, from -180 to 180. What is smaller than a millionth is zero.
fn degrees(angle: f64) -> f64 {
    let degrees = (angle.to_degrees() + 180.0).rem_euclid(360.0) - 180.0;
    if degrees.abs() < 1e-6 { 0.0 } else { degrees }
}

fn space_station(earth: &mut Earth, full: &Harmonics) {
    let orbit = Elements {
        semi_major_axis: earth.body.radius + 400e3,
        eccentricity: 0.001,
        inclination: 51.64_f64.to_radians(),
        node: 1.0,
        periapsis: 2.5,
        mean_longitude: 2.5,
    };
    println!("The plane of the ISS, in degrees per day");
    for (name, field) in [
        ("a ball", None),
        ("J2", Some(&RINGS[..1])),
        ("J2, J3, J4", Some(&RINGS)),
    ] {
        earth.field = field.map(|rings| Harmonics::zonal(EQUATOR, earth.mu, rings));
        let turned = earth.fly(orbit, 10.0, 60.0).node - orbit.node;
        println!("  {name:<16}{:>7.2}", degrees(turned) / 10.0);
    }
    earth.field = Some(full.clone());
    let turned = earth.fly(orbit, 10.0, 60.0).node - orbit.node;
    println!("  {:<16}{:>7.2}", "10 degrees", degrees(turned) / 10.0);
    let [node, _] = drift(earth.mu, &orbit);
    println!("  {:<16}{:>7.2}", "the formula", degrees(node * DAY));
}

fn with_the_sun(earth: &Earth) {
    println!("Orbits that turn once in a year");
    // ANCHOR: sun
    let year = TAU / (365.2422 * DAY);
    for altitude in [400e3, 700e3, 1000e3] {
        let level = Elements {
            semi_major_axis: earth.body.radius + altitude,
            ..Elements::default()
        };
        // The drift of an orbit on the equator, times the cosine of the inclination.
        let [most, _] = drift(earth.mu, &level);
        let inclination = (year / most).acos();
        // ANCHOR_END: sun
        println!(
            "  {:>4.0} km: {:.2}°",
            altitude / 1e3,
            inclination.to_degrees()
        );
        if altitude == 700e3 {
            let orbit = Elements {
                inclination,
                eccentricity: 0.001,
                ..level
            };
            let after = earth.fly(orbit, 91.0, 120.0);
            let turned = degrees(after.node - orbit.node);
            println!("           flown for 91 days: {turned:.1}°, Sun 89.7°");
        }
    }
}

fn perigee(earth: &Earth) {
    println!("The perigee of a long ellipse after 100 days, flown and by the formula");
    for inclination in [28.5_f64, 50.0, 63.43, 80.0] {
        let orbit = Elements {
            semi_major_axis: 2.4e7,
            eccentricity: 0.72,
            inclination: inclination.to_radians(),
            node: 1.0,
            periapsis: 1.0 - TAU / 4.0,
            mean_longitude: 1.0 - TAU / 4.0,
        };
        let after = earth.fly(orbit, 100.0, 120.0);
        let turned = (after.periapsis - after.node) - (orbit.periapsis - orbit.node);
        let [_, formula] = drift(earth.mu, &orbit);
        println!(
            "  {inclination:>5.2}°: {:>6.1}° {:>6.1}°",
            degrees(turned),
            degrees(formula * 100.0 * DAY)
        );
    }
}

fn geostationary(earth: &Earth) {
    const STEP: f64 = 3600.0;
    // ANCHOR: stationary
    let rate = earth.body.spin.rate();
    // On the equator, the bulge adds to the pull. The radius follows from Kepler's law.
    let radius = (0..10).fold(4.2e7_f64, |radius, _| {
        let bulge = 1.5 * RINGS[0] * (EQUATOR / radius).powi(2);
        (earth.mu * (1.0 + bulge) / (rate * rate)).cbrt()
    });
    // ANCHOR_END: stationary
    println!(
        "Geostationary satellites, {:.1} km from the center: longitude",
        radius / 1e3
    );
    let starts = [-150.0_f64, -105.0, 0.0, 75.0, 130.0];
    let mut ships = starts.map(|longitude| {
        let (sin, cos) = longitude.to_radians().sin_cos();
        let axes = earth.body.spin.attitude_at(earth.date);
        axes * StateVector {
            position: DVec3::new(cos, 0.0, sin) * radius,
            velocity: DVec3::new(-sin, 0.0, cos) * (radius * rate),
        }
    });
    for day in 0..=800 {
        if day % 100 == 0 {
            let axes = earth.body.spin.attitude_at(earth.date + f64::from(day));
            let places = ships.map(|ship| {
                let place = axes.inverse() * ship.position;
                format!("{:>7.0}°", place.z.atan2(place.x).to_degrees())
            });
            println!("  day {day:>3} {}", places.concat());
        }
        for hour in 0..24 {
            let time = f64::from(day * 24 + hour) * STEP;
            ships = ships.map(|ship| earth.step(ship, time, STEP));
        }
    }
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let body = &system.bodies[system.index("Earth").ok_or("no Earth")?];
    let full = Harmonics::read(&orbiter, body)?.ok_or("the Earth is a ball")?;
    let mut earth = Earth {
        body,
        mu: GRAVITATIONAL_CONSTANT * body.mass,
        field: None,
        date: Date::new(2026, 12, 28).mjd(),
    };
    space_station(&mut earth, &full);
    println!();
    with_the_sun(&earth);
    println!();
    perigee(&earth);
    println!();
    geostationary(&earth);
    Ok(())
}
