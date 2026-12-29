// harness: run timeout=60
//! The light in the air: how much of the Sun's arrives, and what the sky sends.

use orbiter_core::atmosphere::Atmosphere;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::glam::DVec3;
use orbiter_core::skylight::{
    Colors, Gas, Mixture, Sight, Sky, SunAt, WAVELENGTHS, brightness,
};
use orbiter_core::sunlight::SUNLIGHT;
use volume_3::flight::Failure;

/// A planet with its sky.
fn planet(name: &str, model: &str, radius: f64, mass: f64) -> Result<Sky, Failure> {
    let air = Atmosphere::by_name(model).ok_or("no such model")?;
    let gravity = GRAVITATIONAL_CONSTANT * mass / radius.powi(2);
    let mixture = Mixture::of(name, &air, radius, gravity).ok_or("no air to see")?;
    Ok(Sky::new(mixture))
}

fn at(altitude: f64, elevation: f64) -> Sight {
    Sight {
        altitude,
        up: elevation.to_radians().sin(),
    }
}

// ANCHOR: precise
/// The optical depth to space with ten digits: more and more steps, until nothing
/// changes.
fn precise(mixture: &Mixture, sight: Sight) -> Colors {
    let way = sight
        .crossings(mixture.top, mixture.radius)
        .map_or(0.0, |[_, way]| way);
    let lost = |along: f64| {
        let altitude = sight.altitude_after(along, mixture.radius);
        let parts = mixture.parts.iter();
        parts
            .map(|part| part.spread.density(altitude) * part.extinction())
            .sum::<DVec3>()
    };
    let sum = |steps: u32| {
        let step = way / f64::from(steps);
        let middles = (0..steps).map(|i| lost((f64::from(i) + 0.5) * step));
        middles.sum::<DVec3>() * step
    };
    let mut steps = 1 << 12;
    let mut before = sum(steps);
    loop {
        steps *= 2;
        let now = sum(steps);
        // The error of this sum falls to a quarter each time.
        let better = now + (now - before) / 3.0;
        if (now - before).abs().max_element() < 1e-10 * better.max_element() {
            return better;
        }
        before = now;
    }
}
// ANCHOR_END: precise

/// The color of the sky, for a picture in which white paper in the Sun is 1.
fn look(sky: &Sky, elevation: f64, sun: f64, toward: f64) -> Colors {
    let sight = at(2.0, elevation);
    let Mixture { top, radius, .. } = sky.mixture;
    let way = sight.crossings(top, radius).map_or(0.0, |[_, way]| way);
    let [view, sun] = [elevation, sun].map(f64::to_radians);
    let ahead = view.sin() * sun.sin() + toward * view.cos() * sun.cos();
    let sun = SunAt {
        up: sun.sin(),
        ahead,
    };
    sky.veil(sight, way, sun).light * std::f64::consts::PI
}

fn main() -> Result<(), Failure> {
    // ANCHOR: gases
    println!("the part of the light that is scattered on 100 km, on the ground");
    println!("                       red    green     blue");
    println!(
        "wavelength in nm  {:8.0} {:8.0} {:8.0}",
        1e3 * WAVELENGTHS[0],
        1e3 * WAVELENGTHS[1],
        1e3 * WAVELENGTHS[2]
    );
    let earth = planet("Earth", "EarthAtmJ71G", 6.371_01e6, 5.973_698_968e24)?;
    let mars = planet("Mars", "MarsAtm2006", 3.39e6, 6.418_542e23)?;
    for (name, sky) in [("Earth", &earth), ("Mars", &mars)] {
        for (what, part) in ["gas", "haze"].into_iter().zip(sky.mixture.parts) {
            let Colors { x, y, z } = part.scattering * 1e5;
            println!("{:17} {x:8.3} {y:8.3} {z:8.3}", format!("{name}, {what}"));
        }
    }
    let [air, dioxide] =
        [Gas::Air, Gas::CarbonDioxide].map(|gas| gas.cross_section(0.55));
    println!(
        "a molecule of carbon dioxide scatters {:.2} times as much as one of air",
        dioxide / air
    );
    // ANCHOR_END: gases

    // ANCHOR: rays
    println!("\nthe part of the sunlight that reaches the ground of the Earth");
    println!("elevation         red      green       blue   error of the table");
    for elevation in [90.0, 30.0, 10.0, 5.0, 2.0, 0.0] {
        let sight = at(0.0, elevation);
        let left = (-precise(&earth.mixture, sight)).exp();
        let error = (earth.ray(sight) - left).abs().max_element();
        let Colors { x, y, z } = left;
        println!("{elevation:6}°  {x:10.6} {y:10.6} {z:10.6}   {error:.6}");
    }
    // ANCHOR_END: rays

    // ANCHOR: daylight
    println!("\nthe light on level ground, in lux");
    println!("               Earth                 Mars");
    println!("elevation     Sun      sky        Sun      sky");
    // Mars is 1.52 times as far from the Sun.
    let lights = [(&earth, SUNLIGHT), (&mars, SUNLIGHT / 1.52_f64.powi(2))];
    for elevation in [90.0, 60.0, 30.0, 10.0, 5.0, 0.0, -0.8, -2.0, -4.0, -6.0] {
        let [[a, b], [c, d]] = lights.map(|(sky, sunlight)| {
            let lights = sky.daylight(at(2.0, elevation));
            lights.map(|light| brightness(light) * sunlight)
        });
        println!("{elevation:6}°  {a:8.0} {b:8.1}   {c:8.0} {d:8.1}");
    }
    // ANCHOR_END: daylight

    // ANCHOR: colors
    println!("\nthe sky, if white paper in the Sun is 1");
    println!("                    toward the Sun, 10° high     straight up");
    for (name, sky) in [("Earth", &earth), ("Mars", &mars)] {
        for sun in [60.0, 5.0, 0.0] {
            let [low, high] = [(10.0, 1.0), (90.0, 1.0)]
                .map(|(view, toward)| look(sky, view, sun, toward));
            let show = |color: Colors| {
                let Colors { x, y, z } = color;
                format!("{x:7.4} {y:7.4} {z:7.4}")
            };
            let title = format!("{name}, Sun at {sun}°");
            println!("{title:19} {}   {}", show(low), show(high));
        }
    }
    // ANCHOR_END: colors
    Ok(())
}
