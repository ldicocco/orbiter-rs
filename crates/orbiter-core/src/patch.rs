//! The ground of one tile as a net of triangles.
//!
//! New: the original leaves the drawing to its graphics clients.

use glam::DVec3;

use crate::elevation::Heights;
use crate::frames::Place;
use crate::tiles::Tile;

// ANCHOR: patch
/// The ground of a tile, ready to be drawn. Directions are in the axes of the body.
#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    /// The middle of the tile, in meters from the center of the body.
    pub middle: DVec3,
    /// The points, row by row from the north, in meters from the middle of the tile.
    pub points: Vec<DVec3>,
    /// The direction away from the ground at each point.
    pub normals: Vec<DVec3>,
    /// Where each point is on the picture of the tile: from 0 in the west to 1 in the
    /// east, and from 0 in the north to 1 in the south.
    pub on_picture: Vec<[f64; 2]>,
}

impl Patch {
    /// The cells of a patch from one edge to the other.
    pub const CELLS: u32 = 32;
    /// The points in a row. The first and the last one belong to the skirt.
    const ROW: u32 = Self::CELLS + 3;

    /// The ground of a tile on a body with this radius in meters. Without heights it is
    /// as smooth as a ball.
    pub fn new(tile: Tile, radius: f64, heights: Option<&Heights>) -> Self {
        let size = Tile::size(tile.level);
        let [west, south] = tile.southwest();
        let at = |[right, down]: [f64; 2], height: f64| Place {
            longitude: (west + right * size).to_radians(),
            latitude: (south + (1.0 - down) * size).to_radians(),
            radius: radius + height,
        };
        let middle = DVec3::from(at([0.5; 2], 0.0));
        // The skirt hangs down as far as a cell is wide.
        let skirt = size.to_radians() * radius / f64::from(Self::CELLS);
        let mut patch = Self {
            middle,
            points: Vec::new(),
            normals: Vec::new(),
            on_picture: Vec::new(),
        };
        for (row, column) in (0..Self::ROW)
            .flat_map(|row| (0..Self::ROW).map(move |column| (row, column)))
        {
            // The points of the skirt are below those of the edge.
            let on_picture = [column, row].map(|index| {
                let step = index.saturating_sub(1).min(Self::CELLS);
                f64::from(step) / f64::from(Self::CELLS)
            });
            let is_skirt = [column, row]
                .iter()
                .any(|index| [0, Self::ROW - 1].contains(index));
            let place = at(on_picture, 0.0);
            let ground = heights.map(|heights| heights.ground(place, radius));
            let ground = ground.unwrap_or_default();
            let depth = if is_skirt { skirt } else { 0.0 };
            let point = at(on_picture, ground.elevation - depth);
            patch.points.push(DVec3::from(point) - middle);
            let normal = place.horizon().rotation * ground.normal;
            patch.normals.push(normal);
            patch.on_picture.push(on_picture);
        }
        patch
    }

    /// The corners of all triangles, as numbers of points. From outside, the points of
    /// each triangle go around it to the left, as east goes on to north.
    pub fn triangles() -> impl Iterator<Item = [u32; 3]> {
        let cells = Self::ROW - 1;
        (0..cells * cells).flat_map(move |cell| {
            let northwest = cell / cells * Self::ROW + cell % cells;
            let [northeast, southwest, southeast] =
                [1, Self::ROW, Self::ROW + 1].map(|step| northwest + step);
            [
                [northwest, southwest, northeast],
                [northeast, southwest, southeast],
            ]
        })
    }
}
// ANCHOR_END: patch

#[cfg(test)]
mod tests {
    use super::*;

    const RADIUS: f64 = 6.371e6;

    // ANCHOR: test_seams
    /// Two neighbors have the same points on their common edge.
    #[test]
    fn neighbors_meet() {
        let tile = Tile::at(-80.7, 28.6, 12);
        let east = Tile {
            column: tile.column + 1,
            ..tile
        };
        let [left, right] = [tile, east].map(|tile| Patch::new(tile, RADIUS, None));
        for row in 1..=Patch::CELLS + 1 {
            let [first, last] = [1, Patch::CELLS + 1]
                .map(|column| (row * Patch::ROW + column) as usize);
            let from = left.middle + left.points[last];
            let to = right.middle + right.points[first];
            assert!(from.distance(to) < 1e-6);
        }
    }
    // ANCHOR_END: test_seams

    #[test]
    fn the_triangles_look_outward() {
        let patch = Patch::new(Tile::at(100.0, -40.0, 9), RADIUS, None);
        let up = patch.middle.normalize();
        for corners in Patch::triangles() {
            let [a, b, c] = corners.map(|corner| patch.points[corner as usize]);
            // These axes are left-handed, and so is the cross product in them.
            let outward = (c - a).cross(b - a);
            // The corners of the skirt have no area.
            let Some(outward) = outward.try_normalize() else {
                continue;
            };
            let is_flat = outward.dot(up) > 0.9;
            assert!(is_flat || outward.dot(a) > 0.0, "{corners:?}");
        }
    }

    #[test]
    fn a_flat_cell_cuts_through_the_ball() {
        // The formula s² / 8 R for the middle of a cell of the width s.
        let patch = Patch::new(Tile::at(0.1, 0.1, 10), RADIUS, None);
        let row = Patch::CELLS / 2 * Patch::ROW;
        let [a, b] = [1, 2].map(|column| patch.points[(row + column) as usize]);
        let cell = a.distance(b);
        let middle = patch.middle + (a + b) / 2.0;
        let below = RADIUS - middle.length();
        assert!((below / (cell * cell / 8.0 / RADIUS) - 1.0).abs() < 1e-3);
    }
}
