// harness: run
//! Chapter 20: what remains of a ship, of the Moon and of a depth in 24 bits.

use std::collections::BTreeSet;
use std::ops::Range;

use orbiter_core::constants::ASTRONOMICAL_UNIT;
use orbiter_core::glam::DVec3;

// ANCHOR: model
/// The corners of a ship, 20 meters long: every 25 centimeters there is one.
fn corners() -> impl Iterator<Item = DVec3> {
    let steps = |range: Range<i32>| range.map(|step| f64::from(step) * 0.25);
    steps(0..80).flat_map(move |x| {
        steps(0..8).flat_map(move |y| steps(0..40).map(move |z| DVec3::new(x, y, z)))
    })
}
// ANCHOR_END: model

// ANCHOR: count
/// How many different places the corners have if the picture has its origin at `origin`, and
/// how far the worst of them is from its right place. `offset` is the way from the origin
/// to the ship as it should be.
fn drawn(ship: DVec3, origin: DVec3, offset: DVec3) -> (usize, f64) {
    let mut places = BTreeSet::new();
    let mut worst: f64 = 0.0;
    for corner in corners() {
        let place = (ship + corner - origin).as_vec3();
        places.insert(place.to_array().map(f32::to_bits));
        worst = worst.max((place.as_dvec3() - offset - corner).length());
    }
    (places.len(), worst)
}
// ANCHOR_END: count

// ANCHOR: depths
/// The distance of the near plane, in meters.
const NEAR: f64 = 0.1;
/// The distance of the far plane, for a depth that needs one: behind Neptune.
const FAR: f64 = 1e13;

/// The next distance behind `distance` that has another depth: as usual, with 0 at the near
/// plane and 1 at the far plane.
fn next_usual(distance: f64) -> f64 {
    let scale = FAR / (FAR - NEAR);
    let depth = ((1.0 - NEAR / distance) * scale) as f32;
    NEAR / (1.0 - f64::from(depth.next_up()) / scale)
}

/// The same for the reversed depth, with 1 at the near plane and 0 at infinity.
fn next_reversed(distance: f64) -> f64 {
    let depth = (NEAR / distance) as f32;
    NEAR / f64::from(depth.next_down())
}
// ANCHOR_END: depths

/// A length with a unit that fits.
fn length(meters: f64) -> String {
    match meters {
        _ if meters < 0.0 => "never".to_owned(),
        0.0..1e-3 => format!("{:.2} µm", meters * 1e6),
        1e-3..1.0 => format!("{:.2} mm", meters * 1e3),
        1.0..1e3 => format!("{meters:.2} m"),
        1e3..1e9 => format!("{:.1} km", meters / 1e3),
        _ => format!("{:.1} million km", meters / 1e9),
    }
}

fn main() {
    println!(
        "{} corners of a ship, 100 m from the camera",
        corners().count()
    );
    println!(
        "{:<22}{:>22}{:>22}",
        "the ship is near", "origin in the Sun", "origin in the camera"
    );
    for (name, distance) in [
        ("the Earth", ASTRONOMICAL_UNIT),
        ("Saturn", 9.58 * ASTRONOMICAL_UNIT),
        ("Neptune", 30.1 * ASTRONOMICAL_UNIT),
    ] {
        let ship = DVec3::new(0.6, 0.02, 0.8).normalize() * distance;
        let offset = DVec3::new(30.1, 10.2, 95.3);
        let show = |(places, worst)| format!("{places}, {}", length(worst));
        println!(
            "{name:<22}{:>22}{:>22}",
            show(drawn(ship, DVec3::ZERO, ship)),
            show(drawn(ship, ship - offset, offset)),
        );
    }

    println!("\nThe same distance in the world and on the screen");
    // ANCHOR: pixel
    let pixel = 2.0 * 25.0_f64.to_radians().tan() / 1080.0;
    for distance in [100.0, 4e5, 3.844e8, ASTRONOMICAL_UNIT] {
        let seen = distance as f32;
        let grid = f64::from(seen.next_up()) - f64::from(seen);
        println!(
            "{:>18}: one f32 is {:>10}, one pixel {:>12}",
            length(distance),
            length(grid),
            length(pixel * distance)
        );
    }
    // ANCHOR_END: pixel

    println!("\nWhat must be behind this distance to have another depth");
    println!(
        "{:>18}{:>18}{:>18}",
        "distance", "usual depth", "reversed depth"
    );
    for distance in [1.0, 100.0, 1e4, 1e6, 3.844e8, ASTRONOMICAL_UNIT] {
        println!(
            "{:>18}{:>18}{:>18}",
            length(distance),
            length(next_usual(distance) - distance),
            length(next_reversed(distance) - distance)
        );
    }
}
