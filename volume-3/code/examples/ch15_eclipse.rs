// harness: run data timeout=60
//! Everything that stands in the light: a planet, its air, clouds and rings.

use orbiter_core::almanac::Almanac;
use orbiter_core::atmosphere::Atmosphere;
use orbiter_core::clouds::Clouds;
use orbiter_core::config::Config;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::dates::{Date, utc_to_tt};
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::looks::Looks;
use orbiter_core::skylight::{Eclipse, Mixture, Sight, Sky, brightness};
use orbiter_core::sunlight::{Ball, covered};
use orbiter_core::system::System;
use volume_3::flight::Failure;

// ANCHOR: straight
/// The part of the Sun that is left behind a larger disk, as the original estimates it: a
/// straight line from nothing to everything. C++: `Vessel::IlluminationFactor`.
fn straight(apart: f64, behind: f64, front: f64) -> f64 {
    ((apart + behind - front) / (2.0 * behind)).clamp(0.0, 1.0)
}
// ANCHOR_END: straight

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    let almanac = Almanac::read(&orbiter, &system)?;
    let index = |name: &str| system.index(name).ok_or("no such body");
    let [sun, earth, moon] = [index("Sun")?, index("Earth")?, index("Moon")?];
    let body = &system.bodies[earth];
    let air = Atmosphere::by_name("EarthAtm2006").ok_or("no such model")?;
    let weight = GRAVITATIONAL_CONSTANT * body.mass / body.radius.powi(2);
    let mixture = Mixture::of("Earth", &air, body.radius, weight).ok_or("no air")?;
    let sky = Sky::new(mixture);

    into_the_night(&sky, body.mass);

    let ball = |index: usize, date: f64| Ball {
        position: almanac.states_at(date)[index].position,
        radius: system.bodies[index].radius,
    };
    // ANCHOR: moon
    // How much of the Sun one sees from the northernmost and the southernmost place of
    // the Moon that face it, across the shadow, and from the middle. The light that
    // arrives there has passed the Earth 1.3 seconds before. `air` makes the Earth
    // larger.
    let evening = utc_to_tt(Date::new(2026, 3, 3).mjd());
    let at = |minute: f64| evening + (11.0 + minute / 60.0) / 24.0;
    let left = |minute: f64, seconds: f64, air: f64| -> [f64; 3] {
        let date = at(minute);
        let [sun, mut earth, moon] = [
            (sun, date),
            (earth, date - seconds / 86_400.0),
            (moon, date),
        ]
        .map(|(index, date)| ball(index, date));
        earth.radius += air;
        let away = moon.position - earth.position;
        let axis = (earth.position - sun.position).normalize();
        let aside = (away - axis * away.dot(axis)).normalize();
        [-1.0, 0.0, 1.0].map(|side| {
            let place = moon.position + aside * side * moon.radius;
            1.0 - sun.covered_by(earth, place)
        })
    };
    // ANCHOR_END: moon
    println!("the Moon on 3 March 2026: the part of the Sun that is seen from there");
    println!("   UTC      near edge     middle   far edge");
    for minute in [-70.0, -40.0, -10.0, 0.0, 10.0, 34.0, 60.0, 70.0] {
        let [near, middle, far] = left(minute, 1.3, 0.0);
        let clock = 11.0 * 60.0 + minute;
        let (hour, minute) = ((clock / 60.0).floor(), clock.rem_euclid(60.0));
        println!("  {hour:02}:{minute:02} {near:12.4} {middle:10.4} {far:10.4}");
    }
    println!("\nno direct light on the whole Moon");
    for (seconds, air) in [(0.0, 0.0), (1.3, 0.0), (1.3, 75.0)] {
        let minutes = (0..10 * 100).map(|tenth| f64::from(tenth) / 10.0);
        let dark =
            minutes.filter(|&minute| left(minute, seconds, air * 1000.0)[2] == 0.0);
        if let [first, .., last] = dark.collect::<Vec<_>>()[..] {
            print!("  light on its way for {seconds:.1} s, {air:2.0} km of air: ");
            println!("from 11:{first:04.1} for {:.1} minutes", last - first);
        }
    }

    let [sun_ball, earth_ball, moon_ball] =
        [sun, earth, moon].map(|i| ball(i, at(34.0)));
    let eclipse = Eclipse {
        distance: moon_ball.position.distance(earth_ball.position),
        sun: sun_ball.angular_radius(moon_ball.position),
        apart: 0.0,
    };
    let edge = earth_ball.angular_radius(moon_ball.position) - eclipse.sun;
    println!("\nthe light in the shadow, in millionths of the sunlight");
    println!("  from the axis        red    green     blue   magnitudes");
    for part in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let light = sky.ember(Eclipse {
            apart: edge * part,
            ..eclipse
        });
        let [red, green, blue] = (light * 1e6).to_array();
        println!(
            "{:9.0} km {red:13.1} {green:8.2} {blue:8.3} {:12.1}",
            (edge * part).tan() * eclipse.distance / 1000.0,
            -2.5 * brightness(light).log10(),
        );
    }

    let file = orbiter.read("Config/Earth.cfg")?;
    let clouds = Clouds::from_config(&Config::parse(&file.text), body.radius)?;
    let clouds = clouds.ok_or("no clouds")?;
    println!(
        "\nthe shadow of a cloud at {:.0} km",
        clouds.altitude / 1000.0
    );
    println!("  Sun     beside the cloud");
    for elevation in [90.0, 45.0, 20.0, 5.0, 0.0_f64] {
        let place = DVec3::Y * body.radius;
        let to_sun = DVec3::Y * elevation.to_radians().sin()
            + DVec3::X * elevation.to_radians().cos();
        let crossing = clouds.crossing(body.radius, place, to_sun);
        let beside = body.radius * crossing.angle_between(place);
        println!("{elevation:4.0}° {:12.1} km", beside / 1000.0);
    }

    let saturn = index("Saturn")?;
    let rings = Looks::read(&orbiter, "Saturn")?.rings.ok_or("no rings")?;
    let spin = &system.bodies[saturn].spin;
    println!("\nthe Sun over the rings of Saturn, and the shadow at noon");
    println!("  year   height      from latitude to");
    for year in [2009, 2013, 2017, 2021, 2025, 2029, 2032] {
        let date = Date::new(year, 8, 1).mjd();
        let states = almanac.states_at(date);
        let to_sun = (states[sun].position - states[saturn].position).normalize();
        let axis = spin.attitude_at(date) * DVec3::Y;
        let height = axis.dot(to_sun).asin();
        let [inner, outer] = [rings.inner, rings.outer].map(|edge| {
            shadow(edge, height).map_or("beyond".to_owned(), |latitude| {
                format!("{:.1}°", latitude.to_degrees())
            })
        });
        println!(
            "  {year} {:7.1}° {inner:>10} {outer:>10}",
            height.to_degrees()
        );
    }
    Ok(())
}

// ANCHOR: night
/// A ship at 400 km flies straight into the shadow of the Earth.
fn into_the_night(sky: &Sky, mass: f64) {
    const ALTITUDE: f64 = 400e3;
    const SUN: f64 = 4.65e-3;
    let Mixture { radius, top, .. } = sky.mixture;
    let from_center = radius + ALTITUDE;
    let turn = (GRAVITATIONAL_CONSTANT * mass / from_center.powi(3)).sqrt();
    // The angle from the middle of the Earth to its edge.
    let edge = (radius / from_center).asin();
    println!("into the night at 400 km: how much of the sunlight is left");
    println!("  seconds   Sun over   straight    exact    through the air");
    println!("            the edge       line     area      red     blue");
    for second in (-20..=0).step_by(2).map(f64::from) {
        // At second 0 the last piece of the Sun disappears.
        let apart = edge - SUN - turn * second;
        let part = 1.0 - covered(apart, SUN, edge);
        // The middle of the piece that is left, and how near its light comes to the
        // Earth.
        let middle = ((apart - SUN).max(edge) + apart + SUN) / 2.0;
        let nearest = from_center * middle.sin() / (radius + top);
        let through = part
            * sky.thinned(Sight {
                altitude: top,
                up: -(1.0 - nearest.min(1.0).powi(2)).sqrt(),
            });
        println!(
            "{second:7.0} {:11.2}° {:10.3} {part:8.3} {:8.3} {:8.3}",
            (apart - edge).to_degrees(),
            straight(apart, SUN, edge),
            through.x,
            through.z,
        );
    }
    println!();
}
// ANCHOR_END: night

// ANCHOR: rings
/// The latitude at which a ring with this radius casts its shadow at noon, when the Sun
/// has this height over the rings. `None` if the shadow passes the planet.
fn shadow(edge: f64, height: f64) -> Option<f64> {
    let across = edge * height.sin();
    (across.abs() < 1.0).then(|| height - across.asin())
}
// ANCHOR_END: rings
