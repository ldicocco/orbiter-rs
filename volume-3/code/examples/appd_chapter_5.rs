// harness: run data timeout=120
//! Appendix D: the numbers in the answers to the exercises of Chapter 5.

use std::f64::consts::{E, TAU};

use orbiter_core::constants::STANDARD_GRAVITY;
use orbiter_core::files::Installation;
use volume_3::climb::Climb;
use volume_3::flight::{Failure, Start};
use volume_3::path::{RADIUS, gravity};
use volume_3::rocket::{self, Rocket};

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);

    println!("Exercise 1");
    let [first, _] = Rocket::default().stages;
    println!(
        "  {:.0} m/s and {:.1} t, {:.1} m/s² are left at the start",
        10.0 * STANDARD_GRAVITY,
        10.0 * first.thrust / first.exhaust / 1e3,
        first.thrust / first.mass - STANDARD_GRAVITY
    );

    println!("Exercise 2");
    const SCALE_HEIGHT: f64 = 7.2e3;
    for acceleration in [3.5, 5.0, 10.0] {
        println!(
            "  {acceleration:>4} m/s²: {:.0} m/s, {:.1} kPa",
            (2.0 * acceleration * SCALE_HEIGHT).sqrt(),
            1.225 * acceleration * SCALE_HEIGHT / E / 1e3
        );
    }
    let climb: Vec<_> = Rocket::default().launch(0.1).collect();
    let harder = |a: &&rocket::Climb, b: &&rocket::Climb| {
        a.dynamic_pressure().total_cmp(&b.dynamic_pressure())
    };
    let hardest = climb.iter().max_by(harder).ok_or("a moment")?;
    println!(
        "  the rocket: {:.0} m/s at {:.1} km",
        hardest.velocity.length(),
        hardest.altitude / 1e3
    );

    println!("Exercise 4");
    let speed = |altitude: f64| (gravity(altitude) * (RADIUS + altitude)).sqrt();
    let orbit = speed(200e3);
    for (name, latitude) in [("Kourou", 5.24f64), ("Cape Canaveral", 28.58)] {
        let turn = TAU / 86_164.1 * RADIUS * latitude.to_radians().cos();
        println!("  {name}: {turn:.0} m/s from the ground");
    }
    let turn = 2.0 * orbit * (28.58f64 / 2.0).to_radians().sin();
    println!("  from 28.58° into the plane of the equator: {turn:.0} m/s");

    println!("Exercise 5");
    let radii = [200e3, 400e3].map(|altitude| RADIUS + altitude);
    let mu = gravity(0.0) * RADIUS * RADIUS;
    let middle = (radii[0] + radii[1]) / 2.0;
    let [low, high] = radii.map(|radius| {
        let circle = (mu / radius).sqrt();
        ((mu * (2.0 / radius - 1.0 / middle)).sqrt() - circle).abs()
    });
    println!("  from 200 to 400 km with two burns: {low:.0} + {high:.0} m/s");
    // ANCHOR: higher
    for altitude in [200e3, 300e3, 400e3] {
        let climb = Climb {
            altitude,
            inclination: 28.6,
            steepest: 40.0,
        };
        let start = Start {
            place: [-80.7, 28.6],
            altitude: 100.0,
            speed: 150.0,
            climb: 5.0,
            attack: 6.0,
            ..Start::default()
        };
        let mut flight = start.begin(&orbiter)?;
        let bill = climb.fly(&mut flight, |_, _| ());
        // ANCHOR_END: higher
        let orbit = flight.orbit();
        println!(
            "  directly to {:.0} km: {:.0} m/s, gravity {:.0}, steering {:.0}, {:.0} x {:.0} km",
            altitude / 1e3,
            bill.engines,
            bill.gravity,
            bill.steering,
            (orbit.periapsis_distance() - RADIUS) / 1e3,
            (orbit.apoapsis_distance().ok_or("an ellipse")? - RADIUS) / 1e3
        );
    }
    Ok(())
}
