// harness: run data
//! Chapter 21: the new and the full moons of 2026, compared with those of an observatory.

use std::error::Error;
use std::f64::consts::{PI, TAU};

use orbiter_core::almanac::Almanac;
use orbiter_core::dates::{Date, tt_to_utc, utc_to_tt};
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::sunlight::{lit_part, phase_angle};
use orbiter_core::system::System;

// ANCHOR: elongation
/// The Sun, the Earth and the Moon.
struct Trio {
    almanac: Almanac,
    /// Their numbers in the catalogue.
    bodies: [usize; 3],
}

impl Trio {
    /// How far the Moon is ahead of the Sun in the sky of the Earth, as an angle along the
    /// ecliptic, and the part of the Moon that is lit.
    fn moon_at(&self, date: f64) -> (f64, f64) {
        let states = self.almanac.states_at(date);
        let [sun, earth, moon] = self.bodies.map(|body| states[body].position);
        let [to_sun, to_moon] =
            [sun, moon].map(|body| Place::from(body - earth).longitude);
        let lit = lit_part(phase_angle(moon, sun, earth));
        ((to_moon - to_sun).rem_euclid(TAU), lit)
    }

    /// The date near `guess` at which the Moon is `angle` ahead of the Sun.
    fn date_of(&self, angle: f64, guess: f64) -> f64 {
        /// The days from one new moon to the next, on average.
        const MONTH: f64 = 29.530_59;
        let mut date = guess;
        // The Moon is never much faster or slower than on average, so every correction is
        // at least five times smaller than the one before.
        for _ in 0..20 {
            let missing = angle - self.moon_at(date).0;
            let missing = missing - (missing / TAU).round() * TAU;
            date += missing / TAU * MONTH;
        }
        date
    }
}
// ANCHOR_END: elongation

/// From the U.S. Naval Observatory, in universal time.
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
const FULL: [&str; 13] = [
    "2026-01-03T10:03",
    "2026-02-01T22:09",
    "2026-03-03T11:38",
    "2026-04-02T02:12",
    "2026-05-01T17:23",
    "2026-05-31T08:45",
    "2026-06-29T23:56",
    "2026-07-29T14:36",
    "2026-08-28T04:18",
    "2026-09-26T16:49",
    "2026-10-26T04:12",
    "2026-11-24T14:53",
    "2026-12-24T01:28",
];

fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let trio = Trio {
        almanac: Almanac::read(&orbiter, &system)?,
        bodies: ["Sun", "Earth", "Moon"]
            .map(|name| system.index(name).expect("a body of the solar system")),
    };

    // ANCHOR: evening
    let evening = Date::new(2026, 12, 29).at(18, 0, 0);
    let (ahead, lit) = trio.moon_at(utc_to_tt(evening.mjd()));
    println!("{evening} UT");
    println!(
        "The Moon is {:.0} degrees ahead of the Sun, and {:.0} % of it is lit.",
        ahead.to_degrees(),
        100.0 * lit
    );
    // ANCHOR_END: evening

    println!("\n                          observatory  difference      lit");
    let mut largest: f64 = 0.0;
    for (name, angle, dates) in [("new", 0.0, &NEW[..]), ("full", PI, &FULL)] {
        for text in dates {
            let published = text.parse::<Date>()?.mjd();
            let found = trio.date_of(angle, utc_to_tt(published));
            let (_, lit) = trio.moon_at(found);
            let found = tt_to_utc(found);
            let minutes = (found - published) * 1440.0;
            largest = largest.max(minutes.abs());
            println!(
                "{name:<5} {}  {} {minutes:>+7.2} min {:>6.2} %",
                &Date::from_mjd(found).to_string()[4..],
                &text[11..],
                100.0 * lit
            );
        }
    }
    println!("The largest difference is {largest:.1} minutes.");
    Ok(())
}
