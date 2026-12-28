//! The Delta-glider's outline, measured on the original's mesh (`deltaglider.msh`), with
//! the gear up. Lengths are in meters, and the origin is the ship's center of gravity.

use orbiter_core::glam::DVec2;

use crate::canvas::{Canvas, Color, unit, v};

/// The right half from above: to the right, forward.
const ABOVE: [(f64, f64); 14] = [
    (0.0, 10.7),
    (0.35, 10.4),
    (0.57, 9.85),
    (0.88, 9.75),
    (0.88, 9.28),
    (2.12, 6.92),
    (3.4, 5.25),
    (8.45, -2.92),
    (8.93, -5.2),
    (8.82, -7.05),
    (1.48, -7.08),
    (1.73, -8.03),
    (0.3, -8.03),
    (0.0, -7.1),
];

/// From the right side: forward, up.
const BESIDE: [(f64, f64); 26] = [
    (-8.05, 0.75),
    (-7.15, 0.53),
    (-7.08, 2.38),
    (-5.1, 2.38),
    (-4.3, 1.4),
    (-3.88, 1.55),
    (-0.03, 2.02),
    (6.12, 2.05),
    (7.03, 1.73),
    (7.65, 1.1),
    (9.85, 0.12),
    (10.38, -0.23),
    (10.68, -0.6),
    (10.4, -0.88),
    (9.95, -1.07),
    (8.25, -1.15),
    (6.65, -1.23),
    (4.83, -1.02),
    (3.5, -1.6),
    (-2.55, -1.4),
    (-3.73, -1.38),
    (-4.4, -1.23),
    (-5.12, -1.23),
    (-7.05, -0.7),
    (-7.15, -0.53),
    (-8.05, -0.72),
];

/// The right half from behind: to the right, up.
const BEHIND: [(f64, f64); 15] = [
    (0.0, 2.08),
    (0.95, 2.02),
    (1.57, 1.68),
    (2.05, 1.07),
    (2.17, 0.17),
    (8.18, -0.15),
    (8.78, 2.27),
    (8.93, 2.35),
    (8.5, -0.35),
    (4.0, -1.0),
    (2.3, -1.23),
    (1.57, -1.0),
    (1.27, -1.38),
    (0.6, -1.6),
    (0.0, -1.6),
];

/// Both halves of a symmetric outline.
fn mirrored(half: &[(f64, f64)]) -> Vec<DVec2> {
    let left = half.iter().rev().map(|&(x, y)| v(-x, y));
    half.iter().map(|&(x, y)| v(x, y)).chain(left).collect()
}

/// Draws an outline. `right` and `up` are the directions of its axes, `scale` the length
/// of a meter.
fn draw(
    c: &mut Canvas,
    at: DVec2,
    outline: impl IntoIterator<Item = DVec2>,
    [right, up]: [DVec2; 2],
    scale: f64,
    color: Color,
) {
    let corners = outline
        .into_iter()
        .map(|p| at + (right * p.x + up * p.y) * scale);
    c.fill(corners, color, 1.0);
}

/// From above, with the nose in the direction `heading`, an angle.
pub fn above(c: &mut Canvas, at: DVec2, heading: f64, scale: f64, color: Color) {
    let forward = unit(heading);
    draw(
        c,
        at,
        mirrored(&ABOVE),
        [-forward.perp(), forward],
        scale,
        color,
    );
}

/// From the right side, flying to the right, with the nose `pitch` above the horizon.
pub fn beside(c: &mut Canvas, at: DVec2, pitch: f64, scale: f64, color: Color) {
    let forward = unit(pitch);
    let outline = BESIDE.map(|(x, y)| v(x, y));
    draw(c, at, outline, [forward, forward.perp()], scale, color);
}

/// From behind, rolled to the left by `bank`.
pub fn behind(c: &mut Canvas, at: DVec2, bank: f64, scale: f64, color: Color) {
    let right = unit(bank);
    draw(
        c,
        at,
        mirrored(&BEHIND),
        [right, right.perp()],
        scale,
        color,
    );
}
