// harness: run data
//! Appendix J: numbers for the exercises of Chapter 21.

use std::error::Error;
use std::f64::consts::{PI, TAU};

use orbiter_core::almanac::Almanac;
use orbiter_core::constants::{ASTRONOMICAL_UNIT, DAY, SPEED_OF_LIGHT};
use orbiter_core::dates::{Date, utc_to_tt};
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::stars::{Star, light};
use orbiter_core::sunlight::SUNLIGHT;
use orbiter_core::system::System;

/// The new moons of 2026 from the U.S. Naval Observatory, in universal time.
const NEW: [&str; 12] = [
    "2026-01-18T19:52",
    "2026-02-17T12:01",
    "2026-03-19T01:23",
    "2026-04-17T11:52",
    "2026-05-16T20:01",
    "2026-06-15T02:54",
    "2026-07-14T09:43",
    "2026-08-12T17:37",
    "2026-09-11T03:27",
    "2026-10-10T15:50",
    "2026-11-09T07:02",
    "2026-12-09T00:52",
];

fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let almanac = Almanac::read(&orbiter, &system)?;
    let [sun, earth, moon] = ["Sun", "Earth", "Moon"]
        .map(|name| system.index(name).expect("a body of the solar system"));

    println!("1. The light of all stars of the catalogue");
    // ANCHOR: starlight
    let (_, bytes) = orbiter.read_bytes("Config/CSphere/Data/star.bin")?;
    let stars = Star::read(&bytes);
    let all: f64 = stars.iter().map(|star| light(star.magnitude)).sum();
    let bright = stars.iter().take_while(|star| star.magnitude < 6.0);
    let bright: f64 = bright.map(|star| light(star.magnitude)).sum();
    // A star of magnitude 0 gives 2.54e-6 lux. The sky shows us half of them.
    println!("{} stars: {:.0} of magnitude 0", stars.len(), all);
    println!("those that we can see: {bright:.0}");
    let night = all * 2.54e-6 / 2.0;
    println!(
        "half of all: {night:.5} lux, the full Moon 0.32 lux: {:.0} times more",
        0.32 / night
    );
    // ANCHOR_END: starlight

    println!("\n2. The new moons, with the travel time of light");
    // ANCHOR: travel
    // How far the Moon is ahead of the Sun, when everybody is seen where it was.
    let ahead = |date: f64, light_travels: bool| {
        let longitude = |body: usize| {
            let seen = |date| {
                let states = almanac.states_at(date);
                states[body].position - states[earth].position
            };
            let way = seen(date).length();
            let late = if light_travels {
                way / SPEED_OF_LIGHT / DAY
            } else {
                0.0
            };
            Place::from(seen(date - late)).longitude
        };
        let angle = longitude(moon) - longitude(sun);
        angle - (angle / TAU).round() * TAU
    };
    for light_travels in [false, true] {
        let mut sum = 0.0;
        for text in NEW {
            let published = utc_to_tt(text.parse::<Date>()?.mjd());
            let mut date = published;
            for _ in 0..20 {
                date -= ahead(date, light_travels) / TAU * 29.530_59;
            }
            sum += (date - published) * DAY;
        }
        let average = sum / NEW.len() as f64;
        println!(
            "light travels: {light_travels:<5}  on average {average:>5.0} s later than \
             the observatory"
        );
    }
    // ANCHOR_END: travel

    println!("\n3. The disk of the Sun");
    // ANCHOR: luminance
    let radius = system.bodies[sun].radius;
    for (name, distance) in [("Mercury", 0.387), ("Earth", 1.0), ("Neptune", 30.07)] {
        let distance = distance * ASTRONOMICAL_UNIT;
        let light = SUNLIGHT * (ASTRONOMICAL_UNIT / distance).powi(2);
        // The disk is as large as a piece of a ball around us.
        let size = PI * (radius / distance).powi(2);
        println!(
            "{name:<8} {light:>9.0} lux from {size:.2e} of the sky: {:.2e} cd/m²",
            light / size
        );
    }
    // ANCHOR_END: luminance

    println!("\n4. How long the shadow of the Moon is, in km");
    // ANCHOR: umbra
    let [large, small] = [sun, moon].map(|body| system.bodies[body].radius);
    for (name, from_sun, to_moon) in [
        ("in January, Moon near", 0.983, 356_500.0),
        ("in July, Moon near", 1.017, 356_500.0),
        ("in January, Moon far", 0.983, 406_700.0),
        ("in July, Moon far", 1.017, 406_700.0),
    ] {
        let length = from_sun * ASTRONOMICAL_UNIT / 1e3 * small / (large - small);
        // To the nearest point of the ground.
        let missing = to_moon - 6371.0 - length;
        let wide = 2.0 * small / 1e3 * -missing / length;
        let result = if missing > 0.0 {
            format!("ends {missing:.0} km above the ground")
        } else {
            format!("{wide:.0} km wide on the ground")
        };
        println!("{name:<22} {length:.0}, {result}");
    }
    // ANCHOR_END: umbra
    Ok(())
}
