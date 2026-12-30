// harness: run timeout=300
//! Chapter 10: what light does to the sail of the original.

use std::error::Error;
use std::f64::consts::PI;

use orbiter_core::constants::{ASTRONOMICAL_UNIT, DAY};
use orbiter_core::glam::DVec3;
use orbiter_core::radiation::momentum_flux;
use orbiter_core::scenario::Notes;
use orbiter_extras::sail::{self, BEST_TILT, load};
use orbiter_sim::State;
use orbiter_sim::celestials::Mass;
use orbiter_sim::trial::Trial;

fn main() -> Result<(), Box<dyn Error>> {
    // ANCHOR: tilt
    let pressure = momentum_flux(DVec3::Z * ASTRONOMICAL_UNIT).length();
    println!(
        "the pressure of light near the Earth: {:.2} µPa",
        pressure * 1e6
    );
    println!("\n  tilt  away from the Sun  to the side");
    for tilt in [0.0, 20.0, BEST_TILT.to_degrees(), 45.0, 60.0, 80.0] {
        // The sail stays, and the light comes from another direction.
        let (sin, cos) = f64::to_radians(tilt).sin_cos();
        let light = DVec3::new(sin, 0.0, cos);
        let (push, _) = load(light * pressure, [0.0; 4]);
        let away = push.dot(light);
        let aside = push.cross(light).length();
        println!("{tilt:5.1}° {away:13.2} N {aside:12.2} N");
    }
    // ANCHOR_END: tilt

    // ANCHOR: voyage
    // The sail with its back to the Sun. Nobody touches it, and so its paddles keep it as
    // it is.
    let mut trial = Trial::new(sail::plugin, "nowhere", "SolarSail", Notes::default())?;
    let mass = trial.part::<Mass>().0;
    let weight = mass * 1e3 / (PI * sail::RADIUS.powi(2));
    println!("\n{mass} kg, {weight:.2} g for a square meter");
    println!("day   distance       speed    tilt");
    let mut day = 0;
    for next in [0, 1, 5, 10, 20, 50, 100] {
        const STEP: f64 = 10.0;
        trial.fly((next - day) * (DAY / STEP) as usize, STEP);
        day = next;
        let State { position, velocity } = trial.part();
        println!(
            "{day:3} {:7.2} AU {:6.1} km/s {:6.1}°",
            position.length() / ASTRONOMICAL_UNIT,
            velocity.length() / 1e3,
            position.angle_between(DVec3::Z).to_degrees()
        );
    }
    // ANCHOR_END: voyage
    Ok(())
}
