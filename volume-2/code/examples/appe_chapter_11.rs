// harness: run
//! Appendix E: answers to the exercises of Chapter 11.

use orbiter_core::bodies::find;
use orbiter_core::elements::Orbit;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::units::{Distance, Reading};

fn main() {
    let [sun, earth] = ["Sun", "Earth"].map(|name| find(name).expect("a body"));
    let radius = earth.radius + 2e6;

    println!("Exercise 1");
    let circle = (earth.mu() / radius).sqrt();
    let state = |speed: f64| StateVector {
        position: DVec3::X * radius,
        velocity: DVec3::Z * speed,
    };
    for push in [100.0, 726.0, -726.0] {
        let orbit = Orbit::from_state(state(circle + push), earth.mu());
        let [low, high] = [
            orbit.periapsis_distance(),
            orbit.apoapsis_distance().unwrap(),
        ]
        .map(|distance| Distance(distance - earth.radius));
        println!("{push:>5} m/s: PeA {low}, ApA {high}");
    }

    println!("\nExercise 2");
    let sides = [0.0_f64, 51.6, 60.0, 90.0].map(|angle| angle.to_radians().cos());
    println!("{sides:.2?}");

    println!("\nExercise 3");
    let year = earth.orbit.expect("an orbit").semi_major_axis;
    println!("{}", Distance(year * (earth.mu() / sun.mu()).sqrt()));

    println!("\nExercise 4");
    // At the periapsis the speed is 1.5 times that of the circle.
    let orbit = Orbit::from_state(state(1.5 * circle), earth.mu());
    let from_infinity = (-orbit.mu / orbit.elements.semi_major_axis).sqrt();
    println!(
        "e {:.2}, {} m/s",
        orbit.elements.eccentricity,
        Reading(from_infinity)
    );
    for minutes in [-30.0, 0.0, 30.0, 600.0] {
        let time = orbit.time_to_periapsis(60.0 * minutes);
        let away = orbit.state_at(60.0 * minutes).position.length();
        println!(
            "{minutes:>5} min: PeT {time:>6.0} s, Rad {}",
            Distance(away)
        );
    }

    println!("\nExercise 5");
    let away = 392e6;
    let pull = earth.mu() / f64::powi(away, 2);
    let [here, there] = [year - away, year].map(|distance| sun.mu() / distance.powi(2));
    println!(
        "Earth {pull:.2e}, Sun {there:.2e}, difference {:.2e}",
        here - there
    );
    println!("{:.3}", (here - there) / pull);
}
