// harness: run
//! A launch site in Florida, seen from five frames.
//!
//! Run with: `cargo run -p volume-1 --example ch02_frames`

use orbiter_core::bodies::find;
use orbiter_core::constants::ASTRONOMICAL_UNIT;
use orbiter_core::frames::{Frame, Place, turn};
use orbiter_core::glam::DVec3;

/// The tilt of the Earth's axis and the longitude of the vernal equinox at J2000, both in
/// radians, from the original's `Earth.cfg` (`Obliquity`, `SidRotOffset`).
const OBLIQUITY: f64 = 0.409_092_802_3;
const ROTATION: f64 = 4.889_487_54;

// ANCHOR: places
/// Launch sites, in degrees, from the original's `Config/Earth/Base`.
const CANAVERAL: [f64; 2] = [-80.651_65, 28.584_38];
const OTHERS: [(&str, [f64; 2]); 3] = [
    ("Kourou", [-52.73, 5.2]),
    ("Baikonur", [63.330_002, 45.919_998]),
    ("Vandenberg", [-120.62, 34.58]),
];

fn place([longitude, latitude]: [f64; 2], radius: f64) -> Place {
    Place {
        longitude: longitude.to_radians(),
        latitude: latitude.to_radians(),
        radius,
    }
}
// ANCHOR_END: places

fn print_row(name: &str, axes: &str, point: DVec3) {
    let DVec3 { x, y, z } = point / 1e3;
    let distance = point.length() / 1e3;
    println!("{name:<8} {axes:<24} {x:>11.1} {y:>7.1} {z:>11.1} {distance:>11.1}");
}

fn main() {
    let radius = find("Earth").expect("a body of the catalogue").radius;
    let site = DVec3::from(place(CANAVERAL, radius));

    // ANCHOR: chain
    // The Earth at noon on 1 January 2000, 100.4 degrees after the vernal equinox. First it
    // turns about its axis, then the axis leans toward longitude 90°.
    let earth = Frame {
        origin: place([100.4, 0.0], 0.983 * ASTRONOMICAL_UNIT).into(),
        rotation: turn(DVec3::X * -OBLIQUITY) * turn(DVec3::Y * ROTATION),
    };
    // A ship 400 km above the Gulf of Mexico, level, flying to the northeast.
    let below = place([-84.0, 26.0], radius + 400e3).horizon();
    let ship = Frame {
        origin: DVec3::ZERO,
        rotation: turn(DVec3::Y * -45_f64.to_radians()),
    };
    // Its pilot sits 6 m ahead of the center and looks down by 40 degrees.
    let eye = Frame {
        origin: DVec3::new(0.0, 1.0, 6.0),
        rotation: turn(DVec3::X * -40_f64.to_radians()),
    };
    // ANCHOR_END: chain

    println!("Cape Canaveral, in kilometers:");
    println!(
        "{:<33} {:>11} {:>7} {:>11} {:>11}",
        "from", "x", "y", "z", "distance"
    );
    // ANCHOR: seen
    print_row(
        "Sun",
        "0°, ecliptic north, 90°",
        earth.point_to_parent(site),
    );
    print_row("Earth", "0° E, north pole, 90° E", site);
    print_row("horizon", "east, up, north", below.point_from_parent(site));
    let ship = below * ship;
    print_row("ship", "right, up, forward", ship.point_from_parent(site));
    let eye = ship * eye;
    print_row("eye", "right, up, ahead", eye.point_from_parent(site));
    // ANCHOR_END: seen

    // ANCHOR: noon
    // Where on the Earth is the Sun overhead?
    let noon = Place::from(earth.point_from_parent(DVec3::ZERO));
    // ANCHOR_END: noon
    println!();
    println!(
        "The Sun is overhead at longitude {:+.1}°, latitude {:+.1}°.",
        noon.longitude.to_degrees(),
        noon.latitude.to_degrees(),
    );

    // ANCHOR: roundtrip
    // From the eye back to the ground, directly and by way of the Sun, for 360 places.
    let worst = |way: &dyn Fn(DVec3) -> DVec3| {
        (0..360)
            .map(|longitude| place([f64::from(longitude), 28.6], radius).into())
            .map(|start| (way(start) - start).length())
            .fold(0.0, f64::max)
    };
    let direct = worst(&|start| eye.point_to_parent(eye.point_from_parent(start)));
    let global_eye = earth * eye;
    let detour = worst(&|start| {
        let seen = eye.point_from_parent(start);
        earth.point_from_parent(global_eye.point_to_parent(seen))
    });
    // ANCHOR_END: roundtrip
    println!();
    println!("To the eye and back, a place moves by up to");
    println!("  {direct:.0e} m within the frame of the Earth");
    println!("  {detour:.0e} m by way of the Sun");

    // ANCHOR: courses
    println!();
    println!("From Cape Canaveral, the shortest way");
    for (name, target) in OTHERS {
        let course = place(CANAVERAL, radius).course_to(place(target, radius));
        println!(
            "  to {name:<10} is {:>6.0} km long and begins toward {:>3.0}°",
            course.angle * radius / 1e3,
            course.bearing.to_degrees(),
        );
    }
    // ANCHOR_END: courses

    // ANCHOR: hand
    // The Earth flies toward the longitude that it reaches a quarter of a year later.
    let velocity = DVec3::from(place([190.4, 0.0], 29.8e3));
    let textbook = earth.origin.cross(velocity).normalize();
    let original = velocity.cross(earth.origin).normalize();
    // ANCHOR_END: hand
    println!();
    println!("The Earth's angular momentum points");
    println!("  to y = {:+.0} if it is r × v", textbook.y);
    println!("  to y = {:+.0} if it is v × r", original.y);
}
