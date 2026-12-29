// harness: run tiles
//! What the graphics card gets on the way down to the runway: triangles, and how wrong
//! they are.

use std::env::args;
use std::error::Error;

use orbiter_core::cover::{Supply, Viewer};
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::patch::Patch;
use orbiter_core::system::System;
use orbiter_core::tiles::Tile;

/// The middle of the runway of the Kennedy Space Center, in degrees.
const RUNWAY: [f64; 2] = [-80.694, 28.615];

// ANCHOR: errors
/// How far the flat cells of a tile are below a ball, in meters.
fn sag(tile: Tile, radius: f64) -> f64 {
    let patch = Patch::new(tile, radius, None);
    let depths = Patch::triangles().map(|corners| {
        let corners = corners.map(|corner| patch.points[corner as usize]);
        // The skirt is no part of the ground.
        let is_ground = corners
            .iter()
            .all(|corner| (patch.middle + corner).length() > radius - 0.5);
        let middle = corners.iter().sum::<DVec3>() / 3.0;
        let depth = radius - (patch.middle + middle).length();
        if is_ground { depth } else { 0.0 }
    });
    depths.fold(0.0, f64::max)
}

/// The largest error if a place on a tile is rounded to 32 bits: measured from the center
/// of the planet, and from the middle of the tile.
fn rounding(tile: Tile, radius: f64) -> [f64; 2] {
    let patch = Patch::new(tile, radius, None);
    let error = |place: DVec3| (place - place.as_vec3().as_dvec3()).length();
    let largest = |errors: &mut dyn Iterator<Item = f64>| errors.fold(0.0, f64::max);
    [
        largest(&mut patch.points.iter().map(|point| error(patch.middle + point))),
        largest(&mut patch.points.iter().map(|&point| error(point))),
    ]
}
// ANCHOR_END: errors

fn main() -> Result<(), Box<dyn Error>> {
    let folder = args()
        .nth(1)
        .ok_or("which folder has the files of Orbiter?")?;
    let system = System::read(&Installation::new(folder), "Sol")?;
    let earth = system.bodies.iter().find(|body| body.name == "Earth");
    let earth = earth.ok_or("there is no Earth")?;
    let radius = earth.radius;

    println!("errors in meters");
    println!("level   cell   flat cells   32 bits from the center   from the tile");
    for level in (4..=20).step_by(2) {
        let tile = Tile::at(RUNWAY[0], RUNWAY[1], level);
        let cell = Tile::size(level).to_radians() * radius / f64::from(Patch::CELLS);
        let [center, middle] = rounding(tile, radius);
        let sag = sag(tile, radius);
        println!("{level:5} {cell:6.0} {sag:12.4} {center:25.4} {middle:15.6}");
    }

    // ANCHOR: descent
    println!("\nthe way down to the runway");
    println!(
        "   height   tiles   triangles   without the horizon   behind it by hills"
    );
    let [longitude, latitude] = RUNWAY.map(f64::to_radians);
    let ground = earth.ground_at(RUNWAY);
    for height in [2e6, 400e3, 50e3, 10e3, 1e3, 100.0, 2.0] {
        let place = Place {
            longitude,
            latitude,
            radius: ground + height,
        };
        let viewer = Viewer {
            eye: place.into(),
            ground,
            highest: 0.0,
            coarseness: 512.0 * 2.0 * 25f64.to_radians().tan() / 1080.0,
        };
        let count = |highest: f64| {
            let viewer = Viewer { highest, ..viewer };
            let supply = |tile: Tile| match tile.level {
                ..=19 => Supply::Ready,
                _ => Supply::Missing,
            };
            viewer.cover(supply).len()
        };
        let triangles = Patch::triangles().count();
        // A mountain that is as high as the planet is seen from everywhere.
        let [ball, tiles, all] = [0.0, 9e3, 1e12].map(count);
        println!(
            "{:6} km {tiles:7} {:11} {all:21} {:20}",
            height / 1e3,
            tiles * triangles,
            tiles - ball
        );
    }
    // ANCHOR_END: descent
    Ok(())
}
