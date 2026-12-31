// harness: run timeout=60
//! Chapter 13: how many steps the light in the air needs along a line of sight.

use orbiter_core::atmosphere::Atmosphere;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::skylight::{Mixture, Sight, Sky, Steps, SunAt};
use volume_3::flight::Failure;

const RADIUS: f64 = 6.371_01e6;

/// A line of sight from space that comes down to this altitude, or below the ground.
fn from_space(top: f64, lowest: f64) -> Sight {
    let nearest = (RADIUS + lowest) / (RADIUS + top);
    Sight {
        altitude: top,
        up: -(1.0 - nearest * nearest).sqrt(),
    }
}

/// A line of sight from the ground.
fn from_ground(elevation: f64) -> Sight {
    Sight {
        altitude: 0.0,
        up: elevation.to_radians().sin(),
    }
}

fn main() -> Result<(), Failure> {
    let air = Atmosphere::by_name("EarthAtmJ71G").ok_or("no such air")?;
    let gravity = GRAVITATIONAL_CONSTANT * 5.973_698_968e24 / RADIUS.powi(2);
    let mixture = Mixture::of("Earth", &air, RADIUS, gravity).ok_or("no air to see")?;
    let sky = Sky::new(mixture);
    let top = sky.mixture.top;
    let lines = [
        ("straight up", from_ground(90.0)),
        ("20 degrees high", from_ground(20.0)),
        ("at the horizon", from_ground(0.0)),
        ("space to ground", from_space(top, -1e6)),
        ("grazing at 10 km", from_space(top, 1e4)),
    ];
    let counts = [4, 8, 16, 32];
    print!("error in %, steps:");
    for count in counts {
        print!("{count:7}");
    }
    println!();
    // ANCHOR: errors
    let up = 50_f64.to_radians().sin();
    for (name, sight) in lines {
        let leaves = || sight.crossings(top, RADIUS).map(|[_, way]| way);
        let way = sight.to_ground(RADIUS).or_else(leaves).ok_or("no way")?;
        // The Sun stands at a side of the line.
        let sun = SunAt {
            up,
            ahead: up * sight.up,
        };
        let light = |steps| sky.march(sight, way, sun, steps).light;
        let exact = light(Steps::of(4000));
        print!("{name:18}");
        for count in counts {
            // The worst of all pixels: each has another shift.
            let errors = [0.0, 0.25, 0.5, 0.75].map(|shift| {
                let error = light(Steps { count, shift }) - exact;
                (error / exact).abs().max_element()
            });
            print!("{:7.1}", 100.0 * errors.into_iter().fold(0.0, f64::max));
        }
        println!();
    }
    // ANCHOR_END: errors
    Ok(())
}
