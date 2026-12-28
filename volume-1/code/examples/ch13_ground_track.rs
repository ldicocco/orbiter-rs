// harness: run data
//! Chapter 13: days, sidereal time, the path of a station on the ground, and the moment to
//! launch to it.

use std::f64::consts::{PI, TAU};

use orbiter_core::almanac::Almanac;
use orbiter_core::config::Config;
use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::dates::{Date, tt_to_utc, utc_to_tt};
use orbiter_core::elements::Orbit;
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::scenario::{Relative, Scenario, Whereabouts};
use orbiter_core::system::System;

type Failure = Box<dyn std::error::Error>;

/// A duration in seconds as hours, minutes and seconds.
fn clock(seconds: f64) -> String {
    let sign = if seconds < 0.0 { "-" } else { "" };
    let total = seconds.abs().round() as u64;
    let (hours, minutes) = (total / 3600, total / 60 % 60);
    format!("{sign}{hours}:{minutes:02}:{:02}", total % 60)
}

/// The angle between -180° and 180° that is the same direction.
fn wrapped(angle: f64) -> f64 {
    (angle + PI).rem_euclid(TAU) - PI
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let almanac = Almanac::read(&orbiter, &system)?;
    let find = |name: &str| system.index(name).ok_or("no such body");
    let mu = |name: &str| {
        Ok::<_, Failure>(GRAVITATIONAL_CONSTANT * system.bodies[find(name)?].mass)
    };
    let date = Date::new(2026, 12, 28).at(12, 0, 0).mjd();

    println!("Two kinds of day, in h:min:s, and the tilt of the axis:");
    println!("            star to star    noon to noon    tilt");
    // ANCHOR: days
    let states = almanac.states_at(date);
    for name in [
        "Mercury", "Venus", "Earth", "Mars", "Saturn", "Uranus", "Neptune",
    ] {
        let index = find(name)?;
        let spin = &system.bodies[index].spin;
        let around_sun = states[index] - states[find("Sun")?];
        let year = Orbit::from_state(around_sun, mu("Sun")?);
        // The Sun runs through the sky once a year, against the rotation. If the planet
        // turns backward, its period is negative.
        let axis = spin.attitude_at(date) * DVec3::Y;
        let tilt = axis.angle_between(around_sun.angular_momentum());
        let noon_to_noon = TAU / (spin.rate() - year.mean_motion);
        println!(
            "  {name:<8}{:>14}{:>16}{:>8.1}°",
            clock(spin.period),
            clock(noon_to_noon),
            tilt.to_degrees()
        );
    }
    // ANCHOR_END: days

    println!("\nThe place on the Moon below the Earth, in 2026 and 2027:");
    // ANCHOR: libration
    let [earth, moon] = [find("Earth")?, find("Moon")?];
    let spin = &system.bodies[moon].spin;
    let places = (0..2 * 365 * 4)
        .map(|quarter| Date::new(2026, 1, 1).mjd() + f64::from(quarter) / 4.0)
        .map(|date| {
            let states = almanac.states_at(date);
            let to_earth = states[earth].position - states[moon].position;
            Place::from(spin.attitude_at(date).inverse() * to_earth)
        })
        .map(|place| [place.longitude, place.latitude].map(f64::to_degrees));
    let (low, high) = places.fold(
        ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]),
        |(low, high), place| {
            let each = |f: fn(f64, f64) -> f64, a: [f64; 2]| {
                [f(a[0], place[0]), f(a[1], place[1])]
            };
            (each(f64::min, low), each(f64::max, high))
        },
    );
    println!("  longitude {:>5.1}° to {:>4.1}°", low[0], high[0]);
    println!("  latitude  {:>5.1}° to {:>4.1}°", low[1], high[1]);
    // ANCHOR_END: libration

    println!("\nThe angle of Greenwich, compared with the astronomers' formula:");
    // ANCHOR: greenwich
    let earth = &system.bodies[find("Earth")?];
    for year in [1969, 1981, 2000, 2010, 2026] {
        let utc = Date::new(year, 7, 1).mjd();
        let days = utc - 51_544.5;
        let centuries = days / 36_525.0;
        let astronomers = 280.460_618_37
            + 360.985_647_366_29 * days
            + 0.000_387_933 * centuries * centuries;
        let ours = earth.spin.angle_at(utc_to_tt(utc));
        let error = wrapped(ours - astronomers.to_radians());
        println!(
            "  {year}: {:>6.1}° and {:>6.1}°, {:>5.1} km on the equator",
            ours.to_degrees().rem_euclid(360.0),
            astronomers.rem_euclid(360.0),
            error * earth.radius / 1e3
        );
    }
    // ANCHOR_END: greenwich

    // ANCHOR: station
    let file = orbiter.read("Scenarios/Demo/TODAY.scn")?;
    let scenario = Scenario::from_config(&Config::parse(&file.text))
        .map_err(|mistake| file.wrong(mistake))?;
    let station = scenario
        .ships
        .iter()
        .find(|ship| ship.name == "ISS")
        .ok_or("no station")?;
    let Whereabouts::Orbiting {
        relative: Some(Relative::Orbit(source)),
        ..
    } = &station.place
    else {
        return Err("the station has no elements".into());
    };
    let orbit = Orbit::new(source.elements, mu("Earth")?);
    // ANCHOR_END: station
    println!("\nThe station from noon (TT) on 28 December 2026:");
    println!("   min   latitude  longitude");
    // ANCHOR: track
    let below = |date: f64| {
        let position = orbit.state_at((date - source.epoch) * DAY).position;
        // The axes of the Earth are turned; the position in them is what we need.
        Place::from(earth.spin.attitude_at(date).inverse() * position)
    };
    for minutes in (0..=100).step_by(10) {
        let place = below(date + f64::from(minutes) / 1440.0);
        println!(
            "  {minutes:>4}{:>10.1}°{:>10.1}°",
            place.latitude.to_degrees(),
            place.longitude.to_degrees()
        );
    }
    // ANCHOR_END: track

    // ANCHOR: window
    let pad = Place {
        longitude: -80.6_f64.to_radians(),
        latitude: 28.6_f64.to_radians(),
        radius: earth.radius,
    };
    let pole = orbit.state_at(0.0).angular_momentum().normalize();
    // How far the pad is from the plane of the orbit, as an angle seen from the center.
    let away = |date: f64| {
        let up = earth.spin.attitude_at(date) * DVec3::from(pad).normalize();
        up.dot(pole).asin()
    };
    // ANCHOR_END: window
    println!(
        "\nInclination against the equator: {:.1}°",
        pole.angle_between(earth.spin.attitude_at(date) * DVec3::Y)
            .to_degrees()
    );
    println!("The launch pad passes through the plane of the orbit (UTC):");
    // ANCHOR: windows
    let step = 1.0 / 1440.0;
    let mut first = None;
    for minute in 0..3 * 1440 {
        let start = date + f64::from(minute) * step;
        let (before, after) = (away(start), away(start + step));
        if (before < 0.0) != (after < 0.0) {
            let moment = start + step * before / (before - after);
            // Where a ship flies that passes the pad in this moment.
            let attitude = earth.spin.attitude_at(moment);
            let ahead = (attitude * DVec3::from(pad)).cross(pole);
            let is_north = ahead.dot(attitude * DVec3::Y) > 0.0;
            let toward = if is_north { "northeast" } else { "southeast" };
            println!("  {}  to the {toward}", Date::from_mjd(tt_to_utc(moment)));
            if is_north {
                first.get_or_insert(moment);
            }
        }
    }
    // ANCHOR_END: windows

    println!("\nToo late by this many minutes:");
    // ANCHOR: late
    let moment = first.ok_or("no window")?;
    let speed = orbit.speed(orbit.elements.semi_major_axis);
    for minutes in [1, 2, 5, 10, 30] {
        let angle = away(moment + f64::from(minutes) * step).abs();
        println!(
            "  {minutes:>4}{:>8.0} km from the plane, {:>5.0} m/s to turn it",
            angle * earth.radius / 1e3,
            2.0 * speed * (angle / 2.0).sin()
        );
    }
    // ANCHOR_END: late
    Ok(())
}
