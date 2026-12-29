// harness: run tiles
//! Appendix D: the numbers in the answers to the exercises of Chapter 9.

use std::env::args;
use std::error::Error;
use std::f64::consts::TAU;

use orbiter_core::cover::{Supply, Viewer};
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::DQuat;
use orbiter_core::system::{CelestialBody, System};
use orbiter_core::tiles::Tile;

/// A window with 1080 rows of pixels, which shows 50 degrees.
const COARSENESS: f64 = 512.0 * 2.0 * 0.466_307_658_154_998_6 / 1080.0;
/// The middle of the runway in Florida, and a valley south of Mount Everest, in degrees.
const PLACES: [(&str, [f64; 2]); 2] = [
    ("Florida", [-80.694, 28.615]),
    ("Nepal", [86.7139, 27.8069]),
];

/// How far the horizon is from a height, both in meters.
fn horizon(radius: f64, height: f64) -> f64 {
    (2.0 * radius * height).sqrt()
}

/// Somebody at a height above the ground.
fn viewer(
    body: &CelestialBody,
    position: [f64; 2],
    height: f64,
    highest: f64,
) -> Viewer {
    let ground = body.ground_at(position);
    let [longitude, latitude] = position.map(f64::to_radians);
    let place = Place {
        longitude,
        latitude,
        radius: ground + height,
    };
    Viewer {
        eye: place.into(),
        ground,
        highest,
        coarseness: COARSENESS,
    }
}

fn supply(tile: Tile) -> Supply {
    match tile.level {
        ..=19 => Supply::Ready,
        _ => Supply::Missing,
    }
}

// ANCHOR: highest
/// The highest mountain that can look over the horizon, in meters above the ground below
/// the eye. A higher one can be farther away, so the circle grows until nothing changes.
fn highest(body: &CelestialBody, viewer: &Viewer) -> Option<f64> {
    const DIRECTIONS: u32 = 48;
    const RINGS: u32 = 24;
    let relief = body.relief.as_ref()?;
    let to_horizon = |height: f64| (viewer.ground / (viewer.ground + height)).acos();
    let eye = to_horizon((viewer.eye.length() - viewer.ground).max(1.0));
    let aside = viewer.eye.normalize().any_orthonormal_vector();
    let mut highest = 0.0_f64;
    loop {
        let reach = eye + to_horizon(highest);
        let rings = (1..=RINGS).flat_map(|ring| {
            let angle = reach * f64::from(ring) / f64::from(RINGS);
            (0..DIRECTIONS).map(move |direction| {
                [angle, TAU * f64::from(direction) / f64::from(DIRECTIONS)]
            })
        });
        let heights = rings.map(|[angle, direction]| {
            let axis =
                DQuat::from_axis_angle(viewer.eye.normalize(), direction) * aside;
            let place = Place::from(DQuat::from_axis_angle(axis, angle) * viewer.eye);
            // As coarse as from an altitude of 100 kilometers.
            body.radius + relief.ground(place, 1e5).elevation - viewer.ground
        });
        let found = heights.fold(highest, f64::max);
        if found <= highest {
            return Some(highest);
        }
        highest = found;
    }
}
// ANCHOR_END: highest

// ANCHOR: net
/// The largest error in the middle of a cell, in pixels, if each tile is a net of so many
/// cells: that of the ball, and that of the mountains.
fn errors(
    body: &CelestialBody,
    viewer: &Viewer,
    tiles: &[Tile],
    cells: u32,
) -> Option<[f64; 2]> {
    let relief = body.relief.as_ref()?;
    let mut largest = [0.0_f64; 2];
    for &tile in tiles {
        let pixel = 0.00086 * viewer.distance(tile).max(1.0);
        let cell = Tile::size(tile.level) / f64::from(cells);
        let round = (cell.to_radians() * body.radius).powi(2) / (4.0 * body.radius);
        let heights = relief.below(tile)?;
        let [west, south] = tile.southwest();
        let height = |column: f64, row: f64| {
            let place = Place {
                longitude: (west + column * cell).to_radians(),
                latitude: (south + row * cell).to_radians(),
                radius: body.radius,
            };
            heights.ground(place, body.radius).elevation
        };
        let squares =
            (0..cells).flat_map(|row| (0..cells).map(move |column| (column, row)));
        let rough = squares.map(|(column, row)| {
            let [x, y] = [column, row].map(f64::from);
            // The two triangles of a cell meet in the line between two corners.
            let flat = (height(x, y) + height(x + 1.0, y + 1.0)) / 2.0;
            (height(x + 0.5, y + 0.5) - flat).abs()
        });
        largest[0] = largest[0].max(round / pixel);
        largest[1] =
            rough.fold(largest[1], |largest, error| largest.max(error / pixel));
    }
    Some(largest)
}
// ANCHOR_END: net

fn main() -> Result<(), Box<dyn Error>> {
    let folder = args()
        .nth(1)
        .ok_or("which folder has the files of Orbiter?")?;
    let system = System::read(&Installation::new(folder), "Sol")?;
    let earth = system.bodies.iter().find(|body| body.name == "Earth");
    let earth = earth.ok_or("there is no Earth")?;

    println!("Exercise 1");
    for (name, height) in [("from the beach", 2.0), ("from 11 km", 11e3)] {
        let [eye, summit] =
            [height, 8849.0].map(|height| horizon(earth.radius, height) / 1e3);
        println!(
            "  {name}: {eye:.0} km + {summit:.0} km = {:.0} km",
            eye + summit
        );
    }

    println!("Exercise 2");
    let steepest = 2.0 * 0.0286f64.sqrt().atan();
    // How steep a face has to be at an angle from the point below the eye.
    let needed = |angle: f64| {
        let [across, down] = [
            earth.radius * angle.sin(),
            1600e3 + earth.radius * (1.0 - angle.cos()),
        ];
        angle + across.atan2(down) / 2.0
    };
    let edge = (1..)
        .map(|step| f64::from(step) * 1e-4)
        .find(|&angle| needed(angle) > steepest);
    let edge = edge.ok_or("an edge")?;
    println!(
        "  faces of {:.1}°, a spot of {:.0} km; on a flat sea {:.0} km",
        steepest.to_degrees(),
        2.0 * edge * earth.radius / 1e3,
        2.0 * 1600.0 * (2.0 * steepest).tan()
    );

    println!("Exercise 3");
    const MOON: f64 = 1738e3;
    let eye = horizon(MOON, 1.7);
    println!(
        "  the horizon is {eye:.0} m away, and hides {:.1} m of a rim at 5 km",
        (5000.0 - eye).powi(2) / (2.0 * MOON)
    );

    println!("Exercise 4");
    for (name, position) in PLACES {
        for height in [100.0, 1e4] {
            let bold = viewer(earth, position, height, 9e3);
            let careful = Viewer {
                highest: highest(earth, &bold).ok_or("no heights")?,
                ..bold
            };
            println!(
                "  {name}, {height:5} m: {} tiles for mountains of 9000 m, {} for {:.0} m",
                bold.cover(supply).len(),
                careful.cover(supply).len(),
                careful.highest
            );
        }
    }

    println!("Exercise 5");
    for (name, position) in PLACES {
        let viewer = viewer(earth, position, 1e3, 9e3);
        let tiles = viewer.cover(supply);
        for cells in [16, 32, 64] {
            let [round, rough] =
                errors(earth, &viewer, &tiles, cells).ok_or("no heights")?;
            println!(
                "  {name}, {cells} cells: {:.1} million triangles, the ball {round:.3}, mountains {rough:.1} pixels",
                tiles.len() as f64 * f64::from(2 * cells * cells) / 1e6
            );
        }
    }
    Ok(())
}
