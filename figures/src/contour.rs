//! Lines on which a function of two numbers has the same value.

use std::collections::BTreeMap;

use orbiter_core::glam::DVec2;

use crate::canvas::v;

/// The number of a corner of the grid, column and row.
type Corner = (u32, u32);

/// A function on the corners of a grid, from which any number of contours can be taken.
pub struct Grid {
    corners: BTreeMap<Corner, (DVec2, f64)>,
    cells: u32,
}

impl Grid {
    /// Asks `f` in all corners of `cells` by `cells` cells between two points.
    pub fn new(f: impl Fn(DVec2) -> f64, [low, high]: [DVec2; 2], cells: u32) -> Self {
        let size = (high - low) / f64::from(cells);
        let corners = (0..=cells)
            .flat_map(|i| (0..=cells).map(move |j| (i, j)))
            .map(|(i, j)| {
                let place = low + size * v(f64::from(i), f64::from(j));
                ((i, j), (place, f(place)))
            })
            .collect();
        Self { corners, cells }
    }

    /// The curves on which the function is `level` (marching squares).
    pub fn contour(&self, level: f64) -> Vec<Vec<DVec2>> {
        // A curve goes from edge to edge. An edge is known by its two ends.
        let mut next: BTreeMap<[Corner; 2], Vec<[Corner; 2]>> = BTreeMap::new();
        for (i, j) in (0..self.cells).flat_map(|i| (0..self.cells).map(move |j| (i, j)))
        {
            let edges = [
                [(i, j), (i + 1, j)],
                [(i + 1, j), (i + 1, j + 1)],
                [(i, j + 1), (i + 1, j + 1)],
                [(i, j), (i, j + 1)],
            ];
            let cuts: Vec<_> = edges
                .into_iter()
                .filter(|[a, b]| {
                    (self.corners[a].1 < level) != (self.corners[b].1 < level)
                })
                .collect();
            for [a, b] in cuts.as_chunks::<2>().0 {
                next.entry(*a).or_default().push(*b);
                next.entry(*b).or_default().push(*a);
            }
        }
        let place = |[a, b]: [Corner; 2]| {
            let [(a, fa), (b, fb)] = [self.corners[&a], self.corners[&b]];
            a.lerp(b, (level - fa) / (fb - fa))
        };
        // Open curves first, from their ends; what is left are rings.
        let mut starts: Vec<_> =
            next.iter().map(|(edge, to)| (to.len(), *edge)).collect();
        starts.sort_unstable();
        let mut curves = Vec::new();
        for (_, start) in starts {
            let mut curve = vec![place(start)];
            let mut at = start;
            while let Some(to) = next.get_mut(&at).and_then(Vec::pop) {
                if let Some(back) = next.get_mut(&to) {
                    back.retain(|edge| *edge != at);
                }
                curve.push(place(to));
                at = to;
            }
            if curve.len() > 1 {
                curves.push(curve);
            }
        }
        curves
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_circle_is_one_ring() {
        let grid = Grid::new(|p| p.length(), [v(-1.0, -1.0), v(1.0, 1.0)], 40);
        let [ring] = &grid.contour(0.7)[..] else {
            panic!("one curve");
        };
        assert_eq!(ring.first(), ring.last());
        assert!(ring.iter().all(|p| (p.length() - 0.7).abs() < 1e-3));
    }

    #[test]
    fn a_line_has_two_ends() {
        let grid = Grid::new(|p| p.x + p.y, [v(-1.0, -1.0), v(1.0, 1.0)], 10);
        assert_eq!(grid.contour(0.05).len(), 1);
    }
}
