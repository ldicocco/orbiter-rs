//! The ball for the attitude on a panel.
//!
//! Port of: Src/Vessel/ShuttleA/adiball.cpp

use std::f64::consts::PI;

use glam::{DVec2, DVec3};

use super::Plane;
use crate::ball::{Ball, Layout};
use crate::mesh::Corner;

// ANCHOR: globe
/// The ball consists of so many rings from pole to pole, each with so many pieces.
const RINGS: usize = 12;
const PIECES: usize = 24;

/// Its corners: four for each piece.
// DIVERGES: in the original, neighbors share their corners. Here each piece has its
// own, and so the pieces on the far side can disappear one by one.
pub(super) const CORNERS: usize = 4 * RINGS * PIECES;

/// A corner of the ball in its own axes, and its place on the picture for an upright ball.
/// C++: `ADIBall::MakeBall`.
fn corner(ring: usize, piece: usize) -> (DVec3, DVec2) {
    let [down, around] = [(ring, RINGS), (piece, PIECES)]
        .map(|(part, whole)| part as f64 / whole as f64);
    let [(across, up), (right, ahead)] =
        [PI * down, 2.0 * PI * around].map(f64::sin_cos);
    let place = DVec3::new(right * across, up, ahead * across);
    let picture = DVec2::new(240.0 * (1.0 - down), 2.0 + 480.0 * around);
    (place, picture)
}

/// Shows the side of the ball that the pilot sees. C++: `ADIBall::Redraw2D`.
pub(super) fn show(ball: &Ball, plane: &Plane, corners: &mut [Corner]) {
    /// The size of the picture. Beside that of the upright ball is that of the lying one.
    const PICTURE: DVec2 = DVec2::splat(512.0);
    const LYING: DVec2 = DVec2::new(240.0, 0.0);
    let turned = ball.turned();
    let shift = match ball.layout {
        Layout::Upright => DVec2::ZERO,
        Layout::Lying => LYING,
    };
    let pieces =
        (0..RINGS).flat_map(|ring| (0..PIECES).map(move |piece| (ring, piece)));
    for (piece, (ring, number)) in corners.as_chunks_mut::<4>().0.iter_mut().zip(pieces)
    {
        let places = [[0, 0], [0, 1], [1, 0], [1, 1]]
            .map(|[down, on]| corner(ring + down, number + on))
            .map(|(place, picture)| (turned * place, picture));
        let is_seen = places.iter().map(|(place, _)| place.z).sum::<f64>() > 0.0;
        for (corner, (place, picture)) in piece.iter_mut().zip(places) {
            *corner = if is_seen {
                Corner {
                    place: plane.at(place.x, place.y),
                    picture: (picture + shift) / PICTURE,
                    ..Corner::default()
                }
            } else {
                Corner::default()
            };
        }
    }
}
// ANCHOR_END: globe
