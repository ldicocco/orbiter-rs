//! Which tiles of a planet are worth drawing.
//!
//! New: the original leaves the drawing to its graphics clients.

use std::f64::consts::{FRAC_PI_2, PI};

use glam::DVec3;

use crate::frames::Place;
use crate::tiles::Tile;

// ANCHOR: supply
/// Whether there is a tile to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Supply {
    /// It can be drawn now.
    Ready,
    /// It exists, but it is still on its way.
    Coming,
    /// It does not exist. A quarter of its parent stands in for it.
    Missing,
}
// ANCHOR_END: supply

// ANCHOR: viewer
/// Somebody who looks at a planet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewer {
    /// The eye, in the axes of the planet, in meters from its center.
    pub eye: DVec3,
    /// How far the ground below the eye is from the center, in meters.
    pub ground: f64,
    /// How far the highest mountain is above this ground, in meters.
    pub highest: f64,
    /// A tile may be as wide as this times its distance, and no wider.
    pub coarseness: f64,
}

impl Viewer {
    /// The angle at the center of the planet between the eye and the nearest point of a
    /// tile.
    fn angle_to(&self, tile: Tile) -> f64 {
        let eye = Place::from(self.eye);
        let size = Tile::size(tile.level).to_radians();
        let [west, south] = tile.southwest().map(f64::to_radians);
        // How far the eye is east of the middle of the tile, and then outside of its
        // edges.
        let aside = eye.longitude - (west + size / 2.0);
        let aside = (aside + PI).rem_euclid(2.0 * PI) - PI;
        let aside = (aside.abs() - size / 2.0).max(0.0);
        let (sin, cos) = eye.latitude.sin_cos();
        // The square of half the chord to a point of the nearest meridian.
        let chord = |latitude: f64| {
            let across = (aside / 2.0).sin().powi(2) * cos * latitude.cos();
            ((latitude - eye.latitude) / 2.0).sin().powi(2) + across
        };
        // Where the meridian comes nearest, or the end of the tile that is nearer.
        let foot = sin.atan2(cos * aside.cos());
        let nearest = [foot.clamp(south, south + size), south, south + size]
            .map(chord)
            .into_iter()
            .fold(1.0, f64::min);
        2.0 * nearest.sqrt().asin()
    }

    /// The distance from the eye to the nearest point of a tile, in meters.
    pub fn distance(&self, tile: Tile) -> f64 {
        let angle = self.angle_to(tile);
        let eye = self.eye.length();
        // The theorem of Pythagoras, in a form that does not lose the digits of small
        // angles.
        let across = 2.0 * (angle / 2.0).sin() * (eye * self.ground).sqrt();
        across.hypot(eye - self.ground)
    }
    // ANCHOR_END: viewer

    // ANCHOR: horizon
    /// Whether the planet itself hides a tile, with all mountains that may be on it.
    pub fn is_behind_horizon(&self, tile: Tile) -> bool {
        let to_horizon = |height: f64| {
            let height = height.max(0.0);
            (self.ground / (self.ground + height)).acos()
        };
        // Nobody is lower than the top of the grass.
        let eye = to_horizon((self.eye.length() - self.ground).max(1.0));
        self.angle_to(tile) > (eye + to_horizon(self.highest)).min(FRAC_PI_2)
    }
    // ANCHOR_END: horizon

    // ANCHOR: coarse
    /// Whether a tile looks so large that its children should be used instead.
    pub fn is_too_coarse(&self, tile: Tile) -> bool {
        let width = Tile::size(tile.level).to_radians() * self.ground;
        width > self.coarseness * self.distance(tile)
    }

    // ANCHOR_END: coarse

    // ANCHOR: cover
    /// The tiles that show the visible part of the planet, each point exactly once.
    ///
    /// A tile gives way to its children if at least one of them is there, and if nobody
    /// has to wait for the others.
    pub fn cover(&self, mut ask: impl FnMut(Tile) -> Supply) -> Vec<Tile> {
        let is_visible = |tile: &Tile| !self.is_behind_horizon(*tile);
        let mut chosen = Vec::new();
        let mut waiting: Vec<_> = Tile::ROOTS.into_iter().filter(is_visible).collect();
        while let Some(tile) = waiting.pop() {
            if self.is_too_coarse(tile) {
                let children = tile.children().into_iter();
                let visible: Vec<_> = children.filter(is_visible).collect();
                // Everybody has to be asked, because the question may start the loading.
                let supply: Vec<_> = visible.iter().map(|&child| ask(child)).collect();
                if supply.contains(&Supply::Ready) && !supply.contains(&Supply::Coming)
                {
                    waiting.extend(visible);
                    continue;
                }
            }
            chosen.push(tile);
        }
        chosen
    }
    // ANCHOR_END: cover
}

#[cfg(test)]
mod tests {
    use super::*;

    const RADIUS: f64 = 6.371e6;

    fn above([longitude, latitude]: [f64; 2], height: f64) -> Viewer {
        let place = Place {
            longitude: longitude.to_radians(),
            latitude: latitude.to_radians(),
            radius: RADIUS + height,
        };
        Viewer {
            eye: place.into(),
            ground: RADIUS,
            highest: 0.0,
            coarseness: 0.5,
        }
    }

    // ANCHOR: test_cover
    /// Every tile of a level belongs to exactly one of the chosen ones, or is out of
    /// sight.
    #[test]
    fn nothing_is_shown_twice() {
        const LEVEL: u32 = 10;
        let viewer = above([-80.7, 28.6], 700e3);
        let chosen = viewer.cover(|tile| {
            // The tiles in the east are missing, and their parents have to help.
            match tile {
                tile if tile.level > LEVEL => Supply::Missing,
                tile if tile.level > 7 && tile.column % 4 == 3 => Supply::Missing,
                _ => Supply::Ready,
            }
        });
        for row in 0..Tile::rows(LEVEL) {
            for column in 0..2 * Tile::rows(LEVEL) {
                let tile = Tile {
                    level: LEVEL,
                    row,
                    column,
                };
                let shown = tile.ancestors().filter(|tile| chosen.contains(tile));
                match shown.count() {
                    0 => assert!(viewer.is_behind_horizon(tile), "{tile:?}"),
                    count => assert_eq!(count, 1, "{tile:?}"),
                }
            }
        }
    }
    // ANCHOR_END: test_cover

    #[test]
    fn everybody_waits_for_the_last_child() {
        let viewer = above([-80.7, 28.6], 10e3);
        let late = Tile::at(-80.7, 28.6, 9);
        let chosen = viewer.cover(|tile| match tile {
            tile if tile == late => Supply::Coming,
            tile if tile.level > 14 => Supply::Missing,
            _ => Supply::Ready,
        });
        let parent = late.parent().expect("not the first level");
        let inside = chosen
            .iter()
            .filter(|tile| tile.ancestors().any(|tile| tile == parent));
        assert!(inside.eq([&parent]));
    }

    #[test]
    fn the_nearest_point_is_nearer_than_all_others() {
        let viewer = above([170.0, 60.0], 300e3);
        for (column, row) in
            (0..32).flat_map(|column| (0..16).map(move |row| (column, row)))
        {
            let tile = Tile {
                level: 8,
                row,
                column,
            };
            let [west, south] = tile.southwest();
            let size = Tile::size(8);
            let points = (0..=20).flat_map(|i| (0..=20).map(move |j| [i, j]));
            let nearest = points
                .map(|point| {
                    let [east, north] = point.map(|step| f64::from(step) / 20.0 * size);
                    let point = above([west + east, south + north], 0.0).eye;
                    point.distance(viewer.eye)
                })
                .fold(f64::INFINITY, f64::min);
            let distance = viewer.distance(tile);
            assert!(distance <= nearest * (1.0 + 1e-9), "{tile:?}");
            assert!(distance > nearest - 20e3, "{tile:?}: {distance}, {nearest}");
        }
    }

    #[test]
    fn the_horizon_is_as_far_as_expected() {
        // Two meters above the sea, the horizon is five kilometers away.
        let viewer = above([0.01, 0.01], 2.0);
        let size = Tile::size(16).to_radians() * RADIUS;
        let hidden = |column| {
            let mut tile = Tile::at(0.01, 0.01, 16);
            tile.column += column;
            viewer.is_behind_horizon(tile)
        };
        let first = (0..100).find(|&column| hidden(column)).expect("a horizon");
        assert!((f64::from(first) * size - 5e3).abs() < size, "{first}");
        // A mountain of 2000 meters is visible from 160 kilometers.
        let viewer = Viewer {
            highest: 2000.0,
            ..viewer
        };
        let tile = Tile::at(1.4, 0.01, 16);
        assert!(!viewer.is_behind_horizon(tile));
    }
}
