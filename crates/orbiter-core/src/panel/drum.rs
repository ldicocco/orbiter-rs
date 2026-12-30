//! A lever on a drum, drawn on a flat panel as somebody in front of it sees it.
//!
//! Port of: Src/Vessel/ShuttleA/sliderpair.cpp

use glam::DVec3;

use super::Change;
use crate::mesh::Corner;

// ANCHOR: drum
/// The radius of the drum and the height of the handle on it, in pixels.
const RADIUS: f64 = 105.0;
const HANDLE: f64 = 20.0;

/// The handle at its lowest place, for a point on the axis of the drum: first the four
/// corners of its front, and then those at its foot, which are a little farther apart.
/// C++: `SliderPair::SetVertices`.
pub fn corners(hinge: DVec3) -> [Corner; 8] {
    let ends = [(8.0, 4.0, RADIUS + HANDLE), (10.0, 6.0, RADIUS)];
    let mut corners = [Corner::default(); 8];
    let places = ends.into_iter().flat_map(|(x, y, height)| {
        [[-x, -y], [x, -y], [-x, y], [x, y]]
            .map(|[x, y]| hinge + DVec3::new(x, y, -height))
    });
    for (corner, place) in corners.iter_mut().zip(places) {
        corner.place = place;
    }
    corners
}

/// The way of the handle: 70 degrees for a value of 1.
pub fn turn(hinge: DVec3, eye: DVec3) -> Change {
    Change::Drum {
        hinge,
        angle: -70f64.to_radians(),
        eye,
    }
}
// ANCHOR_END: drum
