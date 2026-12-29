// harness: run tiles
//! Appendix D: the numbers in the answers to the exercises of Chapter 8.

use std::env::args;
use std::error::Error;

use orbiter_core::elevation::spline;
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::system::{CelestialBody, System};
use orbiter_core::tiles::Tile;

fn place([longitude, latitude]: [f64; 2]) -> Place {
    Place {
        longitude: longitude.to_radians(),
        latitude: latitude.to_radians(),
        radius: 1.0,
    }
}

// ANCHOR: way
/// Places along a great circle from one place to another.
fn way(from: Place, to: Place, pieces: u32) -> impl Iterator<Item = Place> {
    let [from, to] = [from, to].map(DVec3::from);
    let axis = from.cross(to).normalize();
    let angle = from.angle_between(to);
    (0..=pieces).map(move |piece| {
        let turned = angle * f64::from(piece) / f64::from(pieces);
        Place::from(DQuat::from_axis_angle(axis, turned) * from)
    })
}
// ANCHOR_END: way

// ANCHOR: warning
/// How far a ship has to climb to be above everything that it will meet in the next 30
/// seconds, in meters, and how many places were asked. The heading is in radians.
fn climb(
    body: &CelestialBody,
    ship: Place,
    heading: f64,
    speed: f64,
) -> Option<(f64, u32)> {
    let relief = body.relief.as_ref()?;
    let height = ship.radius - body.radius;
    let level = relief.level(height - relief.ground(ship, height).elevation);
    let cell = Tile::size(level).to_radians() * body.radius / 256.0;
    let horizon = ship.horizon();
    let ahead = horizon.rotation * DVec3::new(heading.sin(), 0.0, heading.cos());
    let axis = DVec3::from(ship).normalize().cross(ahead);
    let places = (30.0 * speed / cell).ceil();
    let highest = (0..=places as u32)
        .map(|step| {
            let turned = f64::from(step) * cell / body.radius;
            let below = DQuat::from_axis_angle(axis, turned) * DVec3::from(ship);
            relief.ground(Place::from(below), height).elevation
        })
        .fold(f64::NEG_INFINITY, f64::max);
    Some((highest - height, places as u32 + 1))
}
// ANCHOR_END: warning

fn main() -> Result<(), Box<dyn Error>> {
    let folder = args()
        .nth(1)
        .ok_or("which folder has the files of Orbiter?")?;
    let system = System::read(&Installation::new(folder), "Sol")?;
    let earth = system.bodies.iter().find(|body| body.name == "Earth");
    let earth = earth.ok_or("there is no Earth")?;

    println!("Exercise 1");
    for heights in [
        [0.0, 0.0, 0.0, 10.0],
        [0.0, 0.0, 10.0, 10.0],
        [0.0, 10.0, 10.0, 10.0],
    ] {
        let at = |t| spline(heights, t)[0];
        let curve = (0..=100).map(|t| at(f64::from(t) / 100.0));
        let (lowest, highest) = curve
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), y| {
                (low.min(y), high.max(y))
            });
        println!(
            "  {heights:?}: {:.2} at 0.1, {:.2} at 0.5, from {lowest:.2} to {highest:.2}",
            at(0.1),
            at(0.5)
        );
    }

    println!("Exercise 2");
    for (level, cell) in [(10, 1222.0), (11, 611.0)] {
        let farthest = cell / 2f64.sqrt();
        println!(
            "  level {level}: {farthest:.0} m to the next point, {:.0} m too low",
            farthest * 40f64.to_radians().tan()
        );
    }

    println!("Exercise 4");
    let [lima, la_paz] = [[-77.03, -12.05], [-68.15, -16.50]].map(place);
    for place in way(lima, la_paz, 20) {
        let Place {
            longitude,
            latitude,
            ..
        } = place;
        let position = [longitude, latitude].map(f64::to_degrees);
        let height = earth.ground_at(position) - earth.radius;
        println!("  {:8.3}° {:8.3}° {height:6.0} m", position[0], position[1]);
    }

    println!("Exercise 5");
    for (name, position, heading, altitude) in [
        (
            "to Mount Everest from the south",
            [86.925, 27.95],
            0.0,
            8000.0,
        ),
        ("the other way", [86.925, 27.95], 180.0, 8000.0),
        (
            "along the runway in Florida",
            [-80.68, 28.597],
            330.0,
            100.0,
        ),
    ] {
        let ship = Place {
            radius: earth.radius + altitude,
            ..place(position)
        };
        let found = climb(earth, ship, f64::to_radians(heading), 200.0);
        let (climb, places) = found.ok_or("no heights")?;
        println!("  {name}: {climb:.0} m, {places} places");
    }
    Ok(())
}
