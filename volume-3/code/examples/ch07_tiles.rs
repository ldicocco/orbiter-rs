// harness: run tiles
//! The tiles below a runway, what the archives contain, and which tiles somebody needs
//! who comes down to this runway from space. Two numbers choose another longitude and
//! latitude.

use std::env::args;
use std::error::Error;

use orbiter_core::archive::Archive;
use orbiter_core::cover::{Supply, Viewer};
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::tiles::{Layer, Tile};

/// The mean radius of the Earth, in meters.
const RADIUS: f64 = 6.371_01e6;
/// The northern end of the runway of the Kennedy Space Center, in degrees.
const RUNWAY: [f64; 2] = [-80.7067, 28.6321];

// ANCHOR: below
/// The tiles of all levels that contain a place, and the layers that have them.
fn below([longitude, latitude]: [f64; 2], layers: &[(Layer, Archive)]) {
    println!("level     row  column   width x height, km   layers");
    for level in 4..=19 {
        let tile = Tile::at(longitude, latitude, level);
        let height = Tile::size(level).to_radians() * RADIUS / 1e3;
        let width = height * latitude.to_radians().cos();
        let names: Vec<_> = layers
            .iter()
            .filter(|(_, archive)| archive.has(tile))
            .map(|(layer, _)| layer.to_string())
            .collect();
        let Tile { row, column, .. } = tile;
        let names = names.join(" ");
        println!("{level:5} {row:7} {column:7} {width:9.2} x {height:8.2}   {names}");
    }
}
// ANCHOR_END: below

// ANCHOR: descent
/// The tiles that are drawn on the way down to a place.
fn descent([longitude, latitude]: [f64; 2], pictures: &Archive) {
    // A window with 1080 rows of pixels, which shows 50 degrees.
    let pixel = 2.0 * 25f64.to_radians().tan() / 1080.0;
    println!("   height   tiles  finest   tiles that exist  finest");
    for height in [36e6, 2e6, 400e3, 50e3, 10e3, 1e3, 100.0, 2.0] {
        let place = Place {
            longitude: longitude.to_radians(),
            latitude: latitude.to_radians(),
            radius: RADIUS + height,
        };
        let viewer = Viewer {
            eye: place.into(),
            ground: RADIUS,
            highest: 9e3,
            // One point of a picture for each pixel.
            coarseness: 512.0 * pixel,
        };
        let count = |is_there: &dyn Fn(Tile) -> bool| {
            let tiles = viewer.cover(|tile| {
                if is_there(tile) {
                    Supply::Ready
                } else {
                    Supply::Missing
                }
            });
            let finest = tiles.iter().map(|tile| tile.level).max();
            [tiles.len() as u32, finest.unwrap_or(0)]
        };
        let [ideal, finest] = count(&|tile| tile.level <= 21);
        let [real, last] = count(&|tile| pictures.has(tile));
        let height = height / 1e3;
        println!("{height:6} km {ideal:7} {finest:7} {real:18} {last:7}");
    }
}
// ANCHOR_END: descent

fn main() -> Result<(), Box<dyn Error>> {
    let folder = args()
        .nth(1)
        .ok_or("which folder has the files of Orbiter?")?;
    let orbiter = Installation::new(folder);
    let place: Vec<f64> = args()
        .skip(2)
        .filter_map(|text| text.parse().ok())
        .collect();
    let place = <[f64; 2]>::try_from(place).unwrap_or(RUNWAY);

    let open = |planet: &str, layer| Archive::open(&orbiter, planet, layer);
    let layers = [Layer::Surf, Layer::Mask, Layer::Elev, Layer::Cloud];
    let mut earth = Vec::new();
    for layer in layers {
        earth.push((layer, open("Earth", layer)?));
    }
    let [longitude, latitude] = place;
    println!("The tiles at {longitude}°, {latitude}°:");
    below(place, &earth);

    // ANCHOR: census
    println!("\nThe number of tiles in some archives, level by level from 1:");
    let others = [("Moon", Layer::Surf), ("Mars", Layer::Surf)];
    let others =
        others.map(|(planet, layer)| Ok((planet, layer, open(planet, layer)?)));
    let earth_layers = earth
        .iter()
        .map(|(layer, archive)| ("Earth", layer, archive));
    for (planet, layer, archive) in earth_layers {
        report(planet, *layer, archive);
    }
    for other in others
        .into_iter()
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?
    {
        let (planet, layer, archive) = other;
        report(planet, layer, &archive);
    }
    // ANCHOR_END: census

    println!("\nOn the way down from space:");
    let pictures = &earth[0].1;
    descent(place, pictures);
    Ok(())
}

fn report(planet: &str, layer: Layer, archive: &Archive) {
    let census = archive.census();
    let total: usize = census.iter().sum();
    let levels: Vec<_> = census.iter().map(ToString::to_string).collect();
    println!("{planet} {layer}: {total} = {}", levels.join(" + "));
}
