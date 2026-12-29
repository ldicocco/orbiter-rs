// harness: run tiles
//! The height of some places with finer and finer data, the way across a canyon, and what
//! a ship sees of it.

use std::env::args;
use std::error::Error;

use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::system::{CelestialBody, System};
use orbiter_core::tiles::Tile;

/// The levels of the first table.
const LEVELS: [u32; 6] = [4, 6, 8, 10, 12, 17];

/// Places to visit: the body, the name, and the longitude and latitude in degrees.
const PLACES: [(&str, &str, [f64; 2]); 6] = [
    ("Earth", "Mount Everest", [86.925, 27.988]),
    ("Earth", "the Dead Sea", [35.5, 31.5]),
    ("Earth", "the runway at Cape Canaveral", [-80.694, 28.615]),
    ("Mars", "Olympus Mons", [-133.8, 18.65]),
    ("Mars", "Hellas", [66.0, -42.0]),
    ("Moon", "Tycho's central peak", [-11.2, -43.3]),
];

fn place([longitude, latitude]: [f64; 2], body: &CelestialBody) -> Place {
    Place {
        longitude: longitude.to_radians(),
        latitude: latitude.to_radians(),
        radius: body.radius,
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let folder = args()
        .nth(1)
        .ok_or("which folder has the files of Orbiter?")?;
    let system = System::read(&Installation::new(folder), "Sol")?;
    let body = |name: &str| {
        let body = system.bodies.iter().find(|body| body.name == name);
        body.ok_or_else(|| format!("there is no {name}"))
    };

    // ANCHOR: places
    println!("heights in meters, and in brackets the level of the tile that has them");
    println!(
        "{:31}{}",
        "",
        LEVELS.map(|level| format!("{level:11}")).concat()
    );
    for (name, title, at) in PLACES {
        let body = body(name)?;
        let relief = body.relief.as_ref().ok_or("a body without mountains")?;
        print!("{title:31}");
        for level in LEVELS {
            let tile = Tile::at(at[0], at[1], level);
            let heights = relief.around(tile).ok_or("a hole in the ground")?;
            let ground = heights.ground(place(at, body), body.radius);
            print!("{:7.0} ({:2})", ground.elevation, heights.tile.level);
        }
        println!();
    }
    // ANCHOR_END: places

    // ANCHOR: canyon
    println!("\nfrom the south rim of the Grand Canyon to the north, 112.1° west");
    println!("latitude   height   slope   from 50 km   from 5000 km");
    let earth = body("Earth")?;
    let relief = earth.relief.as_ref().ok_or("no mountains")?;
    for step in 0..=12 {
        let latitude = 36.05 + 0.015 * f64::from(step);
        let place = place([-112.1, latitude], earth);
        let [near, high, far] =
            [100.0, 50e3, 5e6].map(|altitude| relief.ground(place, altitude));
        let slope = near.normal.y.acos().to_degrees();
        println!(
            "{latitude:7.3}° {:6.0} m {slope:6.1}° {:10.0} m {:12.0} m",
            near.elevation, high.elevation, far.elevation
        );
    }
    // ANCHOR_END: canyon

    println!("\nthe level that a ship uses at an altitude");
    for altitude in [100.0, 1e3, 3e3, 10e3, 30e3, 100e3] {
        let level = relief.level(altitude);
        let cell = Tile::size(level).to_radians() * earth.radius / 256.0;
        println!(
            "{:6.1} km {level:4} {cell:9.1} m from point to point",
            altitude / 1e3
        );
    }
    Ok(())
}
