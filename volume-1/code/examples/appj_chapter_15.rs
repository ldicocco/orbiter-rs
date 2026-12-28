// harness: run
//! Appendix J: answers to the exercises of Chapter 15.

use std::f64::consts::TAU;

use orbiter_core::bodies::find;
use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::{StateVector, pull};
use orbiter_core::harmonics::Harmonics;
use orbiter_core::integrators::{Method, falling};
use orbiter_golden::gravity_file;

const J2: f64 = 1.082_63e-3;
const EQUATOR: f64 = 6.378_137e6;

fn main() {
    let earth = find("Earth").expect("in the catalogue");
    let mu = earth.mu();

    println!("Exercise 1: the launch window for the ISS");
    // ANCHOR: window
    // How far a plane turns against the ground in one second.
    let ground = TAU / earth.rotation;
    let radius: f64 = earth.radius + 400e3;
    let motion = (mu / radius.powi(3)).sqrt();
    let node =
        -1.5 * J2 * (EQUATOR / radius).powi(2) * motion * 51.64_f64.to_radians().cos();
    for (name, node) in [("a ball", 0.0), ("with the bulge", node)] {
        let minutes = (DAY - TAU / (ground - node)) / 60.0;
        println!("  {name:<15}{minutes:.1} minutes earlier every day");
    }
    // ANCHOR_END: window

    println!("\nExercise 2: orbits that follow the Sun");
    // ANCHOR: mars
    for (name, j2, equator, year) in [
        ("Earth", J2, EQUATOR, 365.25),
        ("Mars", 1.96045e-3, 3.3962e6, 686.98),
    ] {
        let body = find(name).expect("in the catalogue");
        let radius: f64 = body.radius + 400e3;
        let motion = (body.mu() / radius.powi(3)).sqrt();
        let most = 1.5 * j2 * (equator / radius).powi(2) * motion;
        let inclination = (-TAU / (year * DAY) / most).acos().to_degrees();
        println!("  {name}: {inclination:.1}°");
    }
    // ANCHOR_END: mars

    println!("\nExercise 3: the period of Ariel");
    // ANCHOR: ariel
    let uranus = find("Uranus").expect("in the catalogue");
    let ariel = GRAVITATIONAL_CONSTANT * 1.35e21;
    let axis: f64 = 1.9095e8;
    let kepler = TAU * (axis.powi(3) / (uranus.mu() + ariel)).sqrt();
    for (name, j2, radius) in [
        ("measured bulge", 3.343_43e-3, 2.5559e7_f64),
        ("bulge of the file", 0.012, 2.5362e7),
    ] {
        let shorter = 3.0 * j2 * (radius / axis).powi(2) * kepler;
        println!("  {name:<18}{shorter:>4.0} s shorter");
    }
    // ANCHOR_END: ariel

    println!("\nExercise 4: the energy, over the ground and over a ball");
    // ANCHOR: energy
    let field = Harmonics::zonal(EQUATOR, mu, &[J2]);
    let rate = falling(|_, position| pull(-position, mu) + field.sum(position).1);
    let start = StateVector {
        position: DVec3::X * 6.8e6,
        velocity: DVec3::new(0.0, 6000.0, 4700.0),
    };
    let whole = |ship: StateVector| ship.energy(mu) + field.sum(ship.position).0;
    let axis = |ship: StateVector| ship.angular_momentum().y;
    let mut worst = [0.0_f64; 4];
    let mut ship = start;
    for _ in 0..(DAY / 30.0) as u32 {
        ship = Method::Rk8.step(ship, 30.0, &rate);
        let changes = [
            ship.energy(mu) / start.energy(mu) - 1.0,
            whole(ship) / whole(start) - 1.0,
            ship.angular_momentum()
                .angle_between(start.angular_momentum()),
            axis(ship) / axis(start) - 1.0,
        ];
        for (worst, change) in worst.iter_mut().zip(changes) {
            *worst = worst.max(change.abs());
        }
    }
    let [ball, whole, direction, axis] = worst;
    println!("  energy of the ball      {ball:.0e}");
    println!("  with the bulge          {}", tiny(whole));
    println!("  direction of h          {direction:.0e}");
    println!("  its part along the axis {}", tiny(axis));
    // ANCHOR_END: energy

    println!("\nExercise 5: what it costs to stay over a place");
    // ANCHOR: stay
    let field = Harmonics::parse(&gravity_file(0), 10).expect("a field");
    let cost = |longitude: i32| {
        let (sin, cos) = f64::from(longitude).to_radians().sin_cos();
        let (_, lumps) = field.sum(DVec3::new(cos, 0.0, sin) * 4.216_47e7);
        let east = lumps.dot(DVec3::new(-sin, 0.0, cos));
        east.abs() * 365.25 * DAY
    };
    for longitude in [-150, -105, -60, -15, 20, 75, 118, 165] {
        println!("  {longitude:>5}°: {:.1} m/s per year", cost(longitude));
    }
    let most = (-180..180).max_by(|&a, &b| cost(a).total_cmp(&cost(b)));
    println!("  the most at {}°", most.unwrap_or_default());
    // ANCHOR_END: stay
}

/// A change, or that there is none within the accuracy of the integrator.
fn tiny(change: f64) -> String {
    if change < 1e-11 {
        "less than 1e-11".to_owned()
    } else {
        format!("{change:.0e}")
    }
}
