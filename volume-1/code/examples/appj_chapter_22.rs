// harness: run data
//! Appendix J: numbers for the exercises of Chapter 22.

use std::error::Error;
use std::f64::consts::TAU;

use orbiter_core::almanac::Almanac;
use orbiter_core::camera::{GroundObserver, Heading, Target};
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::dates::{Date, utc_to_tt};
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::system::System;

fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let almanac = Almanac::read(&orbiter, &system)?;
    let [earth, moon] =
        ["Earth", "Moon"].map(|name| system.index(name).expect("a body of the system"));
    let radius = system.bodies[earth].radius;

    println!("1. A camera and a satellite");
    // ANCHOR: satellite
    let pull = GRAVITATIONAL_CONSTANT * system.bodies[earth].mass;
    let day: f64 = 86_164.1;
    for distance in [4.0, 6.0, 6.618, 7.0] {
        let camera = TAU * distance * radius / day;
        let satellite = (pull / (distance * radius)).sqrt();
        println!(
            "{distance:>7.3} radii: camera {camera:5.0} m/s, satellite {satellite:5.0} m/s"
        );
    }
    let same = (pull * (day / TAU).powi(2)).cbrt();
    println!(
        "  the same at {:.0} km, {:.3} radii",
        same / 1e3,
        same / radius
    );
    // ANCHOR_END: satellite

    println!("\n2. The Moon sets in Berlin");
    // ANCHOR: moonset
    let observer = GroundObserver {
        longitude: 13.3777_f64.to_radians(),
        latitude: 52.5163_f64.to_radians(),
        altitude: 2.0,
        heading: None,
    };
    let height = |hours: f64| {
        let date = utc_to_tt(Date::new(2026, 12, 29).mjd()) + hours / 24.0;
        let states = almanac.states_at(date);
        let ground = Target {
            position: states[earth].position,
            attitude: system.bodies[earth].spin.attitude_at(date),
            radius,
            ground: true,
        };
        let view = observer.view(&ground, 0.0, states[moon].position);
        let up = (view.position - ground.position).normalize();
        up.dot(view.attitude * DVec3::Z).asin().to_degrees()
    };
    // The Moon sinks all the time between these two hours.
    let when = |goal: f64| {
        let (mut early, mut late) = (6.0, 12.0);
        while late - early > 1e-6 {
            let middle = (early + late) / 2.0;
            if height(middle) > goal {
                early = middle;
            } else {
                late = middle;
            }
        }
        early
    };
    // The air lifts the horizon by 34 minutes of arc, and the Moon has a radius of 16.
    for (name, goal) in [
        ("its center", 0.0),
        ("its upper edge, with air", -50.0 / 60.0),
    ] {
        let hours = when(goal);
        let minutes = (hours.fract() * 60.0).round();
        println!("  {name:<25} {:>2}:{minutes:02}", hours.trunc());
    }
    // ANCHOR_END: moonset

    println!("\n3. A very long lens");
    // ANCHOR: lens
    let moon_radius = system.bodies[moon].radius;
    let real = moon_radius / radius;
    let states = almanac.states_at(utc_to_tt(Date::new(2026, 12, 29).mjd()));
    let gap = states[earth].position.distance(states[moon].position);
    println!("  field of view   distance in km   Moon : Earth");
    for degrees in [90.0_f64, 10.0, 1.0, 0.1] {
        let distance = 3.0 * radius / (degrees.to_radians() / 2.0).tan();
        let ratio = real * distance / (distance + gap);
        println!("{degrees:>15.1} {:>16.0} {ratio:>14.3}", distance / 1e3);
    }
    println!("  in reality {real:>35.3}");
    // ANCHOR_END: lens

    println!("\n4. Over the pole");
    // ANCHOR: pole
    let heading = |azimuth: f64, elevation: f64| Heading {
        azimuth: azimuth.to_radians(),
        elevation: elevation.to_radians(),
    };
    let start = heading(10.0, 80.0).rotation();
    for (azimuth, elevation) in [(190.0, 80.0), (10.0, 100.0)] {
        let end = heading(azimuth, elevation).rotation();
        // Adding zero makes 0 of -0.
        let [x, y, z] = (end * DVec3::Z)
            .to_array()
            .map(|part| (part * 1e3).round() / 1e3 + 0.0);
        let turned = start.angle_between(end).to_degrees();
        println!(
            "  ({azimuth:>3}, {elevation:>3}) looks along ({x:.3}, {y:.3}, {z:.3}), \
             after a turn of {turned:3.0} degrees"
        );
    }
    // ANCHOR_END: pole

    println!("\n5. A key that is held for a second");
    // ANCHOR: frames
    println!("  frames per second   per frame   per second");
    for frames in [30, 60, 120] {
        let seconds = 1.0 / f64::from(frames);
        // The speed grows by this part of the full speed with every frame.
        let turned = |step: f64| -> f64 {
            let speeds = (1..=frames).map(|frame| (f64::from(frame) * step).min(1.0));
            // Half a radian per second is the full speed.
            speeds
                .map(|speed| speed * seconds * 0.5)
                .sum::<f64>()
                .to_degrees()
        };
        println!(
            "{frames:>19} {:>11.1} {:>12.1}",
            turned(0.02),
            turned(seconds / 0.8)
        );
    }
    // ANCHOR_END: frames
    Ok(())
}
