// harness: run
//! When the plane of an orbit passes over a launch pad.

use std::f64::consts::TAU;

use orbiter_core::frames::Place;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::gravity::StateVector;
use orbiter_core::maneuvers::{Crossing, Node};
use volume_3::path::RADIUS;

/// One turn of the Earth under the stars, in seconds.
const DAY: f64 = 86_164.1;

// ANCHOR: pad
/// A ship on a pad at a latitude, seen from the center of the Earth. The pole is up.
fn on_the_pad(latitude: f64) -> StateVector {
    let (up, out) = latitude.sin_cos();
    StateVector {
        position: DVec3::new(out, up, 0.0) * RADIUS,
        velocity: DVec3::Z * RADIUS * out * TAU / DAY,
    }
}
// ANCHOR_END: pad

// ANCHOR: course
/// The direction of an orbit over the ground at the moment when it passes over the pad,
/// from the north to the east. The plane is given by its axis.
fn course(ship: StateVector, node: Node, plane: DVec3) -> f64 {
    // The Earth has carried the pad on, from x toward z.
    let place = DQuat::from_rotation_y(-node.ahead) * ship.position;
    let flight = Place::from(place)
        .horizon()
        .direction_from_parent(place.cross(plane));
    flight.x.atan2(flight.z).to_degrees()
}
// ANCHOR_END: course

fn main() {
    // ANCHOR: clock
    // The plane of the space station: its axis leans away from the pole by 51.6°.
    let station = DQuat::from_rotation_x(51.6_f64.to_radians()) * DVec3::Y;
    println!("latitude   to the northeast   to the southeast    closest");
    for latitude in [0.0, 28.6, 45.0, 51.0, 51.6, 60.0_f64] {
        let ship = on_the_pad(latitude.to_radians());
        let crossing = Crossing::from_ground(ship, DVec3::Y, station);
        let clock = |node: Node| {
            let minutes = (node.time / 60.0).round();
            format!("{:.0}:{:02.0} h", (minutes / 60.0).floor(), minutes % 60.0)
        };
        let launch = |node: Option<Node>| {
            node.map_or("never".to_owned(), |node| {
                format!("{}, {:>3.0}°", clock(node), course(ship, node, station))
            })
        };
        let closest = crossing.closest.map_or(String::new(), clock);
        let line = format!(
            "{latitude:7.1}°{:>19}{:>19}{closest:>11}",
            launch(crossing.descending),
            launch(crossing.ascending),
        );
        println!("{}", line.trim_end());
    }
    // ANCHOR_END: clock
}
