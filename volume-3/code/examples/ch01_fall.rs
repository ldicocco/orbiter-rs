// harness: run data
//! Chapter 1: a column of air that carries itself, the air of all worlds, and a person, a
//! hammer and a feather that fall through it.

use std::iter;

use orbiter_core::atmosphere::{Air, Exponential, US_STANDARD_1976};
use orbiter_core::bodies::find;
use orbiter_core::files::Installation;
use orbiter_core::system::System;
use volume_3::simple::SimpleAir;

type Failure = Box<dyn std::error::Error>;

// ANCHOR: column
/// The weight of all the air above one square meter, in newtons: slice by slice, from an
/// altitude up to where hardly anything is left.
fn weight_above(air: &Exponential, altitude: f64) -> f64 {
    const SLICE: f64 = 10.0;
    let middles = (0..20_000).map(|slice| altitude + (f64::from(slice) + 0.5) * SLICE);
    middles
        .map(|middle| air.at(middle).density * air.gravity * SLICE)
        .sum()
}
// ANCHOR_END: column

// ANCHOR: fall
/// Something that falls straight down.
#[derive(Clone, Copy, Debug)]
struct Falling {
    time: f64,
    altitude: f64,
    speed: f64,
}

/// A fall from rest. The gravity is `(1 + h/R)⁻²` times that on the ground, and
/// `heaviness` is the mass over the drag area, in kg/m².
fn fall(
    start: f64,
    world: World,
    heaviness: f64,
    step: f64,
) -> impl Iterator<Item = Falling> {
    let start = Falling {
        time: 0.0,
        altitude: start,
        speed: 0.0,
    };
    let faster = move |altitude: f64, speed: f64| {
        let gravity = world.gravity * (1.0 + altitude / world.radius).powi(-2);
        gravity - 0.5 * (world.density)(altitude) * speed * speed / heaviness
    };
    iter::successors(Some(start), move |now| {
        // Half a step with the present speed, then a whole one with that in the middle.
        let half = now.speed + faster(now.altitude, now.speed) * step / 2.0;
        let middle = now.altitude - now.speed * step / 2.0;
        Some(Falling {
            time: now.time + step,
            altitude: now.altitude - half * step,
            speed: now.speed + faster(middle, half) * step,
        })
    })
}
// ANCHOR_END: fall

/// What a falling thing knows about a world.
#[derive(Clone, Copy)]
struct World {
    gravity: f64,
    radius: f64,
    density: fn(f64) -> f64,
}

impl World {
    fn new(name: &str, density: fn(f64) -> f64) -> Self {
        let body = find(name).expect("a body of the catalogue");
        Self {
            gravity: body.surface_gravity(),
            radius: body.radius,
            density,
        }
    }
}

fn simple(name: &str, altitude: f64) -> Air {
    SimpleAir::of(name).map_or_else(Air::default, |air| air.at(altitude))
}

/// The highest speed in this air, in m/s.
fn terminal(world: World, heaviness: f64, altitude: f64) -> f64 {
    let gravity = world.gravity * (1.0 + altitude / world.radius).powi(-2);
    (2.0 * gravity * heaviness / (world.density)(altitude)).sqrt()
}

fn main() -> Result<(), Failure> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "data".to_owned());

    let earth = SimpleAir::of("Earth").ok_or("the Earth has air")?;
    println!(
        "the Earth, 288 K everywhere, scale height {:.0} m",
        earth.scale_height()
    );
    println!("  altitude   weight above     pressure");
    for km in [0.0, 5.0, 10.0, 50.0] {
        let altitude = km * 1e3;
        println!(
            "  {km:>5} km{:>12.1} N{:>10.1} Pa",
            weight_above(&earth, altitude),
            earth.at(altitude).pressure
        );
    }

    println!("\nthe air at the mean radius, from the files of the original");
    println!("            pressure    density  temp.   sound     scale     end");
    println!("                  Pa      kg/m³      K     m/s  height, m      km");
    // ANCHOR: worlds
    let system = System::read(&Installation::new(folder), "Sol")?;
    for body in &system.bodies {
        let Some(atmosphere) = body.atmosphere() else {
            continue;
        };
        let ground = atmosphere.on_the_ground();
        // ANCHOR_END: worlds
        let gravity = find(&body.name).ok_or("a known body")?.surface_gravity();
        let height = ground.pressure / (ground.density * gravity);
        println!(
            "  {:<8}{:>10.3e} {:>10.3e} {:>6.0} {:>7.0} {height:>9.1} {:>7.0}",
            body.name,
            ground.pressure,
            ground.density,
            ground.temperature,
            atmosphere.speed_of_sound(&ground),
            atmosphere.limit / 1e3,
        );
    }

    // Mass over drag area, in kg/m²: 80 kg with 0.4 m², 1.3 kg with 0.004 m², 30 g with
    // 0.03 m².
    let things = [("person", 200.0), ("hammer", 325.0), ("feather", 1.0)];
    let worlds = [
        ("Earth", World::new("Earth", |h| simple("Earth", h).density)),
        ("Mars", World::new("Mars", |h| simple("Mars", h).density)),
        ("Moon", World::new("Moon", |_| 0.0)),
    ];
    println!("\na fall from 1.6 m, and the terminal speed near the ground");
    for (place, world) in worlds {
        for (thing, heaviness) in things {
            let down = fall(1.6, world, heaviness, 1e-3)
                .find(|now| now.altitude <= 0.0)
                .ok_or("everything comes down")?;
            let highest = match terminal(world, heaviness, 0.0) {
                speed if speed.is_finite() => format!("{speed:>7.1} m/s"),
                _ => format!("{:>7}", "–"),
            };
            println!(
                "  {place:<6}{thing:<8}{:>6.2} s{:>6.2} m/s{highest}",
                down.time, down.speed
            );
        }
    }

    // A person in a pressure suit, 130 kg with a drag area of 0.75 m².
    let heaviness = 130.0 / 0.75;
    let standard = World::new("Earth", |h| US_STANDARD_1976.at(h).density);
    let jump = || fall(38_969.0, standard, heaviness, 0.01);
    println!("\na jump from 38969 m");
    println!("  time   altitude    speed   terminal   Mach");
    for (index, now) in jump().step_by(2_000).enumerate().skip(1).take(13) {
        println!(
            "{:>4} s {:>8.0} m{:>5.0} m/s{:>7.0} m/s{:>7.2}",
            index * 20,
            now.altitude,
            now.speed,
            terminal(standard, heaviness, now.altitude),
            now.speed / US_STANDARD_1976.speed_of_sound(now.altitude),
        );
    }
    let is_fast =
        |now: &Falling| now.speed > US_STANDARD_1976.speed_of_sound(now.altitude);
    let begin = jump().find(is_fast).ok_or("a fast fall")?;
    let end = jump()
        .skip(5_000)
        .find(|now| !is_fast(now))
        .ok_or("an end")?;
    println!(
        "  faster than sound from {:.0} s ({:.0} m) to {:.0} s ({:.0} m)",
        begin.time, begin.altitude, end.time, end.altitude
    );
    for (name, world) in [("standard air", standard), ("simple air", worlds[0].1)] {
        let fastest = fall(38_969.0, world, heaviness, 0.01)
            .take(20_000)
            .max_by(|a, b| a.speed.total_cmp(&b.speed))
            .ok_or("a fall")?;
        println!(
            "  {name:<13} fastest after {:.1} s: {:.0} m/s at {:.0} m",
            fastest.time, fastest.speed, fastest.altitude
        );
    }
    Ok(())
}
