// harness: run data
//! What the files say about the shapes of the planets, and how long a satellite of the Moon
//! lives.
//!
//! Run with: `cargo run -p volume-1 --example ch15_lumps`

use orbiter_core::constants::{DAY, GRAVITATIONAL_CONSTANT};
use orbiter_core::dates::Date;
use orbiter_core::elements::{Elements, Orbit};
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::pull;
use orbiter_core::harmonics::Harmonics;
use orbiter_core::integrators::{Method, falling};
use orbiter_core::system::{CelestialBody, System};

type Failure = Box<dyn std::error::Error>;

fn body<'a>(system: &'a System, name: &str) -> Result<&'a CelestialBody, Failure> {
    let index = system.index(name).ok_or("no such body")?;
    Ok(&system.bodies[index])
}

/// How strong the parts of the Earth's field are for the ISS.
fn parts(orbiter: &Installation, earth: &CelestialBody) -> Result<(), Failure> {
    println!("400 km above the Earth, in millionths of the pull of the ball");
    let field = |degree| {
        let mut earth = earth.clone();
        if let Some((_, degrees)) = &mut earth.shape.field {
            *degrees = degree;
        }
        Harmonics::read(orbiter, &earth)
    };
    // ANCHOR: parts
    let radius = earth.radius + 400e3;
    let mu = GRAVITATIONAL_CONSTANT * earth.mass;
    // Places all over the globe, and the strongest pull there.
    let places = (0..36).flat_map(|i| {
        (-8..=8).map(move |j| {
            let [longitude, latitude] = [i, j].map(|step| f64::from(step * 10));
            DVec3::from(Place {
                longitude: longitude.to_radians(),
                latitude: latitude.to_radians(),
                radius,
            })
        })
    });
    let strongest = |low: &Harmonics, high: &Harmonics| {
        places
            .clone()
            .map(|place| (high.sum(place).1 - low.sum(place).1).length())
            .fold(0.0, f64::max)
            / (mu / (radius * radius))
    };
    // ANCHOR_END: parts
    let ball = Harmonics::zonal(earth.radius, mu, &[]);
    let mut low = ball;
    for degree in [2, 4, 10, 20, 50] {
        let high = field(degree)?.ok_or("a ball")?;
        println!(
            "  degrees {:>2} to {degree:>2}: {:>7.1}",
            low.degree + 1,
            strongest(&low, &high) * 1e6
        );
        low = high;
    }
    Ok(())
}

/// The bulge of each planet as the program computes it, in parts of the measured one.
fn bulges(orbiter: &Installation, system: &System) -> Result<(), Failure> {
    println!("The bulge in the files, in parts of the measured one");
    // J₂ in millionths and the radius of the equator in km, from NASA's fact sheets.
    for (name, j2, equator) in [
        ("Earth", 1082.63, 6378.137),
        ("Mars", 1960.45, 3396.2),
        ("Jupiter", 14_736.0, 71_492.0),
        ("Saturn", 16_298.0, 60_268.0),
        ("Uranus", 3343.43, 25_559.0),
        ("Neptune", 3411.0, 24_764.0),
    ] {
        // ANCHOR: bulges
        let field = Harmonics::read(orbiter, body(system, name)?)?.ok_or("a ball")?;
        // Over the pole and far away, only the bulge is left.
        let far = 1e10;
        let (potential, _) = field.sum(DVec3::Y * far);
        let in_file = potential * far.powi(3) / field.mu;
        let measured = j2 * 1e-6 * (equator * 1e3_f64).powi(2);
        // ANCHOR_END: bulges
        println!("  {name:<8} {:.2}", in_file / measured);
    }
    Ok(())
}

/// How low a satellite of the Moon comes, every ten days.
fn around_the_moon(orbiter: &Installation, system: &System) -> Result<(), Failure> {
    const STEP: f64 = 120.0;
    let moon = body(system, "Moon")?;
    let mu = GRAVITATIONAL_CONSTANT * moon.mass;
    let field = Harmonics::read(orbiter, moon)?.ok_or("the Moon is a ball")?;
    let date = Date::new(2026, 12, 28).mjd();
    let equator = moon.spin.equator_at(date).rotation();
    println!("A satellite 100 km above the Moon: its lowest height in km");
    println!("  day         0-9 10-19 20-29 30-39 40-49 50-59 60-69 70-79 80-89");
    for inclination in [0.0_f64, 11.0, 30.0, 45.0, 86.0] {
        let orbit = Elements {
            semi_major_axis: moon.radius + 100e3,
            eccentricity: 0.001,
            inclination: inclination.to_radians(),
            node: 1.0,
            ..Elements::default()
        };
        let mut ship = equator * Orbit::new(orbit, mu).state_at(0.0);
        let mut line = format!("  {inclination:>2.0}°     ");
        for decade in 0..9 {
            // ANCHOR: moon
            let mut lowest = f64::INFINITY;
            for number in 0..(10.0 * DAY / STEP) as u32 {
                let time = f64::from(decade) * 10.0 * DAY + f64::from(number) * STEP;
                let rate = falling(|part, position| {
                    let date = date + (time + part) / DAY;
                    let axes = moon.spin.attitude_at(date);
                    let (_, lumps) = field.sum(axes.inverse() * position);
                    pull(-position, mu) + axes * lumps
                });
                ship = Method::Rk8.step(ship, STEP, rate);
                lowest = lowest.min(ship.position.length() - moon.radius);
            }
            // ANCHOR_END: moon
            if lowest < 0.0 {
                line.push_str(" crash");
                break;
            }
            line.push_str(&format!("{:>6.0}", lowest / 1e3));
        }
        println!("{line}");
    }
    Ok(())
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());
    let orbiter = Installation::new(folder);
    let system = System::read(&orbiter, "Sol")?;
    parts(&orbiter, body(&system, "Earth")?)?;
    println!();
    bulges(&orbiter, &system)?;
    println!();
    around_the_moon(&orbiter, &system)
}
