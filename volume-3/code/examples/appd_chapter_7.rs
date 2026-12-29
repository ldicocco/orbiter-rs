// harness: run tiles
//! Appendix D: the numbers in the answers to the exercises of Chapter 7.

use std::collections::{BTreeMap, VecDeque};
use std::env::args;
use std::error::Error;
use std::f64::consts::TAU;

use orbiter_core::archive::Archive;
use orbiter_core::cover::{Supply, Viewer};
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::tiles::{Layer, Tile};

/// The mean radius of the Earth, in meters.
const RADIUS: f64 = 6.371_01e6;

// ANCHOR: quadkey
/// The way from the top to a tile, one digit for each level.
fn quadkey(tile: Tile) -> String {
    let digits: Vec<_> = tile
        .ancestors()
        .filter(|tile| tile.parent().is_some())
        .map(|Tile { row, column, .. }| {
            char::from(b'0' + (2 * (row % 2) + column % 2) as u8)
        })
        .collect();
    digits.into_iter().rev().collect()
}
// ANCHOR_END: quadkey

/// Somebody above a place, with a window of so many rows of pixels, which shows 50
/// degrees.
fn viewer([longitude, latitude]: [f64; 2], height: f64, rows: f64) -> Viewer {
    let place = Place {
        longitude,
        latitude,
        radius: RADIUS + height,
    };
    Viewer {
        eye: place.into(),
        ground: RADIUS,
        highest: 9e3,
        coarseness: 512.0 * 2.0 * 25f64.to_radians().tan() / rows,
    }
}

// ANCHOR: orbit
/// How many different tiles an orbit needs, and how often one is read that was there
/// before, if only `kept` tiles are remembered.
fn orbit(pictures: &Archive, kept: usize) -> [usize; 2] {
    const MOMENTS: u32 = 100;
    let tilt = 51.6f64.to_radians();
    let mut memory: VecDeque<Tile> = VecDeque::new();
    let mut times_read: BTreeMap<_, usize> = BTreeMap::new();
    for moment in 0..=MOMENTS {
        let angle = TAU * f64::from(moment) / f64::from(MOMENTS);
        let latitude = (tilt.sin() * angle.sin()).asin();
        let longitude = (tilt.cos() * angle.sin()).atan2(angle.cos());
        // The Earth turns below the orbit, by 23 degrees in each round.
        let longitude = longitude - 23f64.to_radians() * angle / TAU;
        let tiles = viewer([longitude, latitude], 400e3, 1080.0).cover(|tile| {
            if pictures.has(tile) {
                Supply::Ready
            } else {
                Supply::Missing
            }
        });
        for tile in tiles {
            match memory.iter().position(|&known| known == tile) {
                Some(index) => {
                    memory.remove(index);
                }
                None => {
                    *times_read
                        .entry((tile.level, tile.row, tile.column))
                        .or_default() += 1
                }
            }
            memory.push_front(tile);
        }
        memory.truncate(kept);
    }
    let read: usize = times_read.values().sum();
    [times_read.len(), read - times_read.len()]
}
// ANCHOR_END: orbit

fn main() -> Result<(), Box<dyn Error>> {
    let folder = args()
        .nth(1)
        .ok_or("which folder has the files of Orbiter?")?;
    let orbiter = Installation::new(folder);
    let pictures = Archive::open(&orbiter, "Earth", Layer::Surf)?;

    println!("Exercise 1");
    let sydney = Tile::at(151.2, -33.9, 6);
    println!(
        "  {}, and its parent {}",
        sydney.path(),
        Tile::at(151.2, -33.9, 5).path()
    );

    println!("Exercise 2");
    let all = 2 * u64::from(Tile::rows(19)).pow(2);
    let there = pictures.census().last().copied().unwrap_or(0);
    println!(
        "  {all} tiles, {:.0} TB; {there} are there, one in {:.1} million",
        all as f64 * 131_200.0 / 1e12,
        all as f64 / there as f64 / 1e6
    );

    println!("Exercise 3");
    for rows in [1080.0, 2160.0] {
        let place = [-80.7067f64, 28.6321].map(f64::to_radians);
        let viewer = viewer(place, 400e3, rows);
        println!(
            "  {rows} rows: τ = {:.3}, {} tiles",
            viewer.coarseness,
            viewer.cover(|_| Supply::Ready).len()
        );
    }

    println!("Exercise 4");
    for (name, longitude) in [
        ("the Vehicle Assembly Building", -80.6517),
        ("three kilometers to the east", -80.6210),
        ("just east of 90° west", -89.999),
        ("just west of it", -90.001),
    ] {
        println!("  {} {name}", quadkey(Tile::at(longitude, 28.5844, 17)));
    }

    println!("Exercise 5");
    for kept in [300, 700, 2000] {
        let [different, again] = orbit(&pictures, kept);
        println!(
            "  {kept} kept: {different} different tiles, {again} times one was read again"
        );
    }
    Ok(())
}
