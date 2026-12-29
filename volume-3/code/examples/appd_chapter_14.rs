// harness: run timeout=60
//! Answers to the exercises of Volume 3, Chapter 14.

use std::f64::consts::PI;

use orbiter_core::atmosphere::Atmosphere;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::glam::DVec3;
use orbiter_core::skylight::{Colors, Mixture, Sight, Sky, SunAt};
use volume_3::flight::Failure;

const RADIUS: f64 = 6.371_01e6;
const MASS: f64 = 5.973_698_968e24;

/// The air of the Earth.
fn earth() -> Result<Mixture, Failure> {
    let air = Atmosphere::by_name("EarthAtmJ71G").ok_or("no such model")?;
    let gravity = GRAVITATIONAL_CONSTANT * MASS / RADIUS.powi(2);
    Ok(Mixture::of("Earth", &air, RADIUS, gravity).ok_or("no air to see")?)
}

/// The color of the sky straight up, if white paper in the Sun is 1.
fn zenith(sky: &Sky, sun: f64) -> Colors {
    let up = Sight {
        altitude: 0.0,
        up: 1.0,
    };
    let sun = sun.to_radians().sin();
    let way = sky.mixture.top;
    sky.veil(
        up,
        way,
        SunAt {
            up: sun,
            ahead: sun,
        },
    )
    .light
        * PI
}

fn show(Colors { x, y, z }: Colors) -> String {
    format!("{x:7.4} {y:7.4} {z:7.4}")
}

fn main() -> Result<(), Failure> {
    let earth = earth()?;

    println!("1. how far a dark mountain can be seen, in km");
    println!("   haze       red  green   blue");
    for (name, factor) in [("none", 0.0), ("as here", 1.0), ("10 times", 10.0)] {
        let [gas, haze, _] = earth.parts.map(|part| part.extinction());
        // The contrast falls to 2 percent.
        let far = 50f64.ln() / (gas + haze * factor) / 1e3;
        let Colors { x, y, z } = far;
        println!("   {name:8} {x:5.0}  {y:5.0}  {z:5.0}");
    }

    println!("2. the part of the Sun's light at an elevation of 2°");
    for (name, altitude) in [("sea", 0.0), ("Everest", 8.85e3), ("airliner", 11e3)] {
        let sight = Sight {
            altitude,
            up: 2f64.to_radians().sin(),
        };
        let way = sight
            .crossings(earth.top, earth.radius)
            .map_or(0.0, |[_, way]| way);
        println!("   {name:9} {}", show(earth.left(sight, way)));
    }

    println!("3. sunrise in an orbit at 400 km");
    let sky = Sky::new(earth);
    let from_center = RADIUS + 400e3;
    let rate = (GRAVITATIONAL_CONSTANT * MASS / from_center.powi(3)).sqrt();
    println!("   lowest point of the ray   seconds   red   green    blue");
    // The ray touches the ground at the beginning.
    let angle_at = |lowest: f64| ((RADIUS + lowest) / from_center).acos();
    let begin = angle_at(0.0);
    for lowest in [0.0, 10e3, 20e3, 30e3, 50e3, 100e3] {
        let seconds = (begin - angle_at(lowest)) / rate;
        // At the edge of the air the ray goes down toward its lowest point.
        let down = ((RADIUS + lowest) / (RADIUS + earth.top)).min(1.0);
        let edge = Sight {
            altitude: earth.top,
            up: -(1.0 - down * down).sqrt(),
        };
        let left = sky.thinned(edge);
        println!(
            "   {:15.0} km {seconds:13.1}   {}",
            lowest / 1e3,
            show(left)
        );
    }

    println!("4. the sky straight up with more air, for a Sun at 60°");
    for factor in [1.0, 5.0, 20.0] {
        let mut thick = earth;
        thick.parts[0].scattering *= factor;
        println!(
            "   {factor:4} times   {}",
            show(zenith(&Sky::new(thick), 60.0))
        );
    }

    println!("5. the sky straight up, for a Sun at −4°");
    let mut poor = earth;
    poor.parts[2].absorption = DVec3::ZERO;
    for (name, sky) in [("with ozone", &sky), ("without", &Sky::new(poor))] {
        let color = zenith(sky, -4.0);
        let part = color / color.max_element();
        println!("   {name:11} {}", show(part));
    }
    Ok(())
}
