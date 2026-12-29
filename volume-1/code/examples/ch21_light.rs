// harness: run data
//! Chapter 21: how much light falls on the planets, and how little comes from the stars.

use std::error::Error;
use std::f64::consts::PI;

use orbiter_core::almanac::Almanac;
use orbiter_core::constants::ASTRONOMICAL_UNIT;
use orbiter_core::dates::Date;
use orbiter_core::files::Installation;
use orbiter_core::stars::{Star, StarBrightness, light};
use orbiter_core::sunlight::{Ball, SUNLIGHT, illuminance};
use orbiter_core::system::System;

// ANCHOR: reflected
/// The light that a full disk sends to an observer, in lux. `albedo` is the part of the light
/// that comes straight back, compared with a white disk of the same size.
fn reflected(albedo: f64, radius: f64, distance: f64) -> f64 {
    SUNLIGHT * albedo * (radius / distance).powi(2)
}
// ANCHOR_END: reflected

fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let almanac = Almanac::read(&orbiter, &system)?;
    let states = almanac.states_at(Date::new(2026, 8, 12).mjd());

    println!("Sunlight on 12 August 2026");
    println!("            distance        light   the Sun is   exposure");
    println!("                  AU          lux  wide, in '      value");
    let sun = Ball {
        position: states[0].position,
        radius: system.bodies[0].radius,
    };
    let planets = system.bodies.iter().zip(&states);
    for (body, state) in planets.filter(|(body, _)| body.parent == Some(0)) {
        let distance = state.position.distance(sun.position);
        let lux = illuminance(distance);
        println!(
            "{:<9} {:>10.3} {lux:>12.0} {:>12.1} {:>10.1}",
            body.name,
            distance / ASTRONOMICAL_UNIT,
            sun.angular_radius(state.position).to_degrees() * 120.0,
            (lux / PI / 1.2).log2(),
        );
    }

    println!("\nLight from a full disk, in lux");
    let [earth, moon] = [6.371e6, 1.7374e6];
    let between = 3.844e8;
    let moonlight = reflected(0.12, moon, between);
    println!("the Moon, on the Earth   {moonlight:>6.2}");
    println!(
        "the Earth, on the Moon   {:>6.2}",
        reflected(0.37, earth, between)
    );

    // ANCHOR: stars
    let (_, bytes) = orbiter.read_bytes("Config/CSphere/Data/star.bin")?;
    let stars = Star::read(&bytes);
    let drawn = StarBrightness::default();
    println!("\nStars, down to a magnitude");
    println!("magnitude    number   light of one   on the screen");
    for magnitude in [0.0, 2.0, 4.0, 6.0, 8.0, 10.0] {
        let number = stars.partition_point(|star| star.magnitude <= magnitude);
        let one = Star {
            magnitude,
            ..stars[0]
        };
        let [.., blue] = drawn.color(&one);
        let shown = if magnitude <= drawn.faintest {
            blue
        } else {
            0.0
        };
        println!(
            "{magnitude:>9.0} {number:>9} {:>14.5} {shown:>15.2}",
            light(magnitude),
        );
    }
    // ANCHOR_END: stars

    // ANCHOR: photograph
    /// The light of a star with magnitude 0, in lux.
    const MAGNITUDE_0: f64 = 2.54e-6;
    // A pixel of a picture with 900 lines and a field of view of 50 degrees.
    let pixel = (2.0 * 25_f64.to_radians().tan() / 900.0).powi(2);
    let paper = SUNLIGHT / PI;
    println!("\nIn a photograph in which white paper in the sunlight is white");
    for (name, magnitude) in [("Sirius", stars[0].magnitude), ("a faint star", 6.0)] {
        let luminance = MAGNITUDE_0 * light(magnitude) / pixel;
        println!(
            "{name:<12} is {:.0e} of white. Expose {:.0e} times longer!",
            luminance / paper,
            paper / luminance
        );
    }
    // ANCHOR_END: photograph
    Ok(())
}
