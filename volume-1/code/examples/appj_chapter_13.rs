// harness: run data
//! Appendix J: answers to the exercises of Chapter 13.

use orbiter_core::almanac::Almanac;
use orbiter_core::constants::{DAY, MJD_J2000};
use orbiter_core::dates::{Date, tt_to_utc};
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::system::{Spin, System};

type Failure = Box<dyn std::error::Error>;

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let body = |name: &str| {
        let index = system.index(name).ok_or("no such body")?;
        Ok::<_, Failure>(&system.bodies[index])
    };
    let earth = body("Earth")?;

    println!("Exercise 1: the Earth turns backward");
    // ANCHOR: backward
    let year = 365.256_36 * DAY;
    for period in [earth.spin.period, -earth.spin.period] {
        let day = 1.0 / (1.0 / period - 1.0 / year);
        println!(
            "  day of {:.1} s, {:.2} days in a year",
            day.abs(),
            (year / day).abs()
        );
    }
    // ANCHOR_END: backward

    println!("\nExercise 2: stars near the pole, in degrees");
    // ANCHOR: stars
    // Right ascension and declination are longitude and latitude on the equator of J2000.
    let equator = earth.spin.equator_at(MJD_J2000).rotation();
    let star = |right_ascension: f64, declination: f64| {
        equator
            * DVec3::from(Place {
                longitude: right_ascension.to_radians(),
                latitude: declination.to_radians(),
                radius: 1.0,
            })
    };
    let stars = [star(37.95, 89.26), star(279.23, 38.78), star(211.10, 64.38)];
    println!("   year   Polaris   Vega   Thuban");
    for year in [-2800, 2026, 2100, 13_700] {
        let pole = earth.spin.attitude_at(Date::new(year, 1, 1).mjd()) * DVec3::Y;
        let [polaris, vega, thuban] =
            stars.map(|star| star.angle_between(pole).to_degrees());
        println!("  {year:>5}{polaris:>10.1}{vega:>7.1}{thuban:>9.1}");
    }
    // ANCHOR_END: stars

    println!("\nExercise 3: the speed of the ground at three launch sites");
    // ANCHOR: speed
    for (name, latitude) in [
        ("Kourou", 5.2_f64),
        ("Cape Canaveral", 28.6),
        ("Baikonur", 45.9),
    ] {
        let place = Place {
            longitude: 0.0,
            latitude: latitude.to_radians(),
            radius: earth.radius,
        };
        let speed = earth.spin.velocity_of_ground(place.into()).length();
        println!("  {name:<15}{speed:>4.0} m/s");
    }
    // ANCHOR_END: speed

    println!("\nExercise 4: the Sun in Greenwich on 28 December 2026");
    // ANCHOR: sunrise
    let almanac = Almanac::read(&orbiter, &system)?;
    let [sun, center] = ["Sun", "Earth"].map(|name| system.index(name).unwrap_or(0));
    let greenwich = Place {
        longitude: 0.0,
        latitude: 51.48_f64.to_radians(),
        radius: earth.radius,
    };
    let altitude = |date: f64| {
        let states = almanac.states_at(date);
        let to_sun = states[sun].position - states[center].position;
        let local = earth.spin.attitude_at(date).inverse() * to_sun;
        let seen = greenwich.horizon().point_from_parent(local);
        Place::from(seen).latitude.to_degrees()
    };
    // The air lifts the Sun by half a degree, and its upper edge comes first.
    const RISE: f64 = -0.83;
    let midnight = Date::new(2026, 12, 28).mjd();
    for minute in 0..1440 {
        let date = midnight + f64::from(minute) / 1440.0;
        let (before, after) = (altitude(date), altitude(date + 1.0 / 1440.0));
        if (before < RISE) != (after < RISE) {
            let what = if after > before { "rises" } else { "sets " };
            println!("  {what} {} UTC", Date::from_mjd(tt_to_utc(date)));
        }
    }
    // ANCHOR_END: sunrise

    println!("\nExercise 5: the ground of Jupiter's equator");
    // ANCHOR: jupiter
    let jupiter = body("Jupiter")?;
    for (name, period) in [("file", jupiter.spin.period), ("real", 35_729.685)] {
        let spin = Spin {
            period,
            ..jupiter.spin
        };
        let velocity = spin.velocity_of_ground(DVec3::X * jupiter.radius).length();
        let outward = velocity.powi(2) / jupiter.radius;
        println!(
            "  {name}: {:>5.2} h, {:>5.1} km/s, {outward:>5.1} m/s² outward",
            period / 3600.0,
            velocity / 1e3
        );
    }
    // ANCHOR_END: jupiter
    Ok(())
}
