//! Clouds: a layer around a planet that turns on its own, and the map of its holes.
//!
//! Port of: Src/Orbiter/Planet.cpp
//! Not ported: `BrightenClouds` and `CloudMicrotextureAlt`, which tell a graphics
//!   client how to paint

use std::f64::consts::{PI, TAU};

use glam::DVec3;

use crate::archive::TileSource;
use crate::config::{Config, Mistake};
use crate::constants::DAY;
use crate::files::{FileError, Installation};
use crate::frames::Place;
use crate::pictures::{Picture, Shades};
use crate::tiles::{Layer, Tile};

// ANCHOR: clouds
/// The clouds of a planet. C++: the members of `Planet` whose names begin with `cloud`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clouds {
    /// How high they are, in meters. C++: `cloudalt`.
    pub altitude: f64,
    /// In how many seconds they go once around the planet. C++: `crot_t`.
    pub period: Option<f64>,
    /// How much of the light arrives in their shadow: 0 in a black one, and 1 if there is
    /// none. C++: `cloudshadowcol`.
    pub through: f64,
}

impl Clouds {
    /// The clouds in the file of a planet with this radius. Most planets have none.
    pub fn from_config(config: &Config, radius: f64) -> Result<Option<Self>, Mistake> {
        if config
            .number("MinCloudResolution")?
            .is_none_or(|level| level < 1.0)
        {
            return Ok(None);
        }
        let altitude = config.number("CloudAlt")?;
        Ok(Some(Self {
            altitude: altitude.unwrap_or(0.001 * radius),
            period: config
                .number("CloudRotPeriod")?
                .filter(|period| *period > 0.0),
            through: config.number("CloudShadowDepth")?.unwrap_or(1.0),
        }))
    }

    /// How far the clouds are ahead of the ground in the east at a Modified Julian
    /// Date, in radians. C++: `Planet::Update`.
    pub fn lead(&self, date: f64) -> f64 {
        self.period
            .map_or(0.0, |period| (date * DAY / period).fract() * TAU)
    }

    // ANCHOR: crossing
    /// Where a ray from a place below the clouds goes through them. The place is seen
    /// from the center of the planet, and `radius` is that of the planet.
    pub fn crossing(&self, radius: f64, place: DVec3, direction: DVec3) -> DVec3 {
        let layer = radius + self.altitude;
        let from_center = place.length();
        let below = (layer - from_center) * (layer + from_center);
        let along = place.dot(direction);
        // The solution of a quadratic equation, written so that nothing large is
        // subtracted.
        let way = below / (along + (along * along + below).max(0.0).sqrt());
        place + direction * way
    }
    // ANCHOR_END: crossing
}
// ANCHOR_END: clouds

// ANCHOR: map
/// How opaque the clouds are all around a planet. It stays compressed, as the graphics
/// card wants it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CloudMap {
    /// The same map in several sizes, the largest first.
    pub sizes: Vec<Shading>,
    /// Their colors, if they are not white.
    pub colors: Option<Picture>,
}

/// A picture without colors.
#[derive(Clone, Debug, PartialEq)]
pub struct Shading {
    /// The number of blocks in a row.
    pub columns: usize,
    /// Blocks of 4 × 4 pixels, row by row from the north pole and from 180° west.
    pub blocks: Vec<Shades>,
}

/// Puts the tiles of a level together. Each has `EDGE` rows with `EDGE` pieces. A tile
/// that is missing leaves a hole.
fn together<T: Copy + Default, const EDGE: usize>(
    level: u32,
    mut read: impl FnMut(Tile) -> Option<Vec<T>>,
) -> Vec<T> {
    let rows = Tile::rows(level);
    let width = 2 * rows as usize * EDGE;
    let mut pieces = vec![T::default(); width * rows as usize * EDGE];
    for (row, column) in (0..rows).flat_map(|row| (0..2 * rows).map(move |c| (row, c)))
    {
        let Some(tile) = read(Tile { level, row, column }) else {
            continue;
        };
        let first = (row as usize * width + column as usize) * EDGE;
        for (line, tile) in tile.as_chunks::<EDGE>().0.iter().take(EDGE).enumerate() {
            pieces[first + line * width..][..EDGE].copy_from_slice(tile);
        }
    }
    pieces
}

impl Shading {
    /// The opacities of a picture.
    fn of(picture: &Picture) -> Self {
        let [columns, rows] = [picture.width, picture.height].map(|size| size / 4);
        let block = |[left, top]: [usize; 2]| {
            Shades::pack(std::array::from_fn(|pixel| {
                let [x, y] = [left + pixel % 4, top + pixel / 4];
                picture.pixels[y * picture.width + x][3]
            }))
        };
        let blocks = (0..rows)
            .flat_map(|row| (0..columns).map(move |column| [4 * column, 4 * row]));
        Self {
            columns,
            blocks: blocks.map(block).collect(),
        }
    }

    /// The opacities of a level, copied from its files without unpacking a single block.
    fn of_level(source: &TileSource, level: u32) -> Self {
        const HEADER: usize = 128;
        let blocks = together::<_, 128>(level, |tile| {
            let file = source.read(tile)?;
            let (header, blocks) = file.split_at_checked(HEADER)?;
            // Eight bytes of opacity, and eight of white color.
            let opacity = |both: &[u8; 16]| both.first_chunk().copied().map(Shades);
            (header[84..88] == *b"DXT5")
                .then(|| blocks.as_chunks().0.iter().filter_map(opacity).collect())
        });
        Self {
            columns: 2 * Tile::rows(level) as usize * 128,
            blocks,
        }
    }

    /// All opacities, row by row.
    pub fn unpack(&self) -> Vec<u8> {
        let lines = self.blocks.chunks(self.columns.max(1)).flat_map(|blocks| {
            let blocks: Vec<_> = blocks.iter().map(|block| block.unpack()).collect();
            let line = |row| {
                let parts = blocks
                    .iter()
                    .flat_map(|pixels| pixels.as_chunks::<4>().0[row]);
                parts.collect::<Vec<_>>()
            };
            [0, 1, 2, 3].map(line)
        });
        lines.flatten().collect()
    }

    /// The opacity of a pixel. East of the last one comes the first one again.
    fn pixel(&self, x: usize, y: usize) -> f64 {
        let x = x % (4 * self.columns);
        let block = self.blocks.get(y / 4 * self.columns + x / 4);
        let pixels = block.or(self.blocks.last()).copied().unwrap_or_default();
        f64::from(pixels.unpack()[y % 4 * 4 + x % 4]) / 255.0
    }
}
// ANCHOR_END: map

impl CloudMap {
    // ANCHOR: read
    /// The clouds of a planet, or `None` if there is no picture of them. No size is wider
    /// than `widest` pixels.
    pub fn read(
        orbiter: &Installation,
        planet: &str,
        widest: usize,
    ) -> Result<Option<Self>, FileError> {
        if planet == "Titan" {
            // Its cloud is the same everywhere: it is the haze of `skylight`.
            return Ok(None);
        }
        let source = TileSource::open(orbiter, planet, Layer::Cloud);
        let fits = |level: &u32| (1024 << (level - 4)) <= widest;
        let levels = (4..=9).take_while(fits);
        let levels = levels.take_while(|&level| source.has(Tile::at(0.0, 0.0, level)));
        let sizes: Vec<_> = levels
            .map(|level| Shading::of_level(&source, level))
            .collect();
        let whole = if sizes.is_empty() {
            let globe = |bytes: &[u8]| Picture::globe(bytes, 8);
            orbiter.read_picture(&format!("Textures/{planet}_cloud.tex"), globe)?
        } else {
            Some(Self::picture(&source, 4))
        };
        let Some(whole) = whole else {
            return Ok(None);
        };
        // The smallest tiles are still too large for a planet in the distance.
        let halves = std::iter::successors(Some(whole.clone()), |picture| {
            (picture.width > 64).then(|| picture.halved())
        });
        let smaller = halves
            .filter(|half| sizes.is_empty() || half.width < 1024)
            .map(|half| Shading::of(&half));
        let smaller: Vec<_> = smaller.collect();
        let is_white = whole
            .pixels
            .iter()
            .all(|[r, g, b, _]| [r, g, b] == [&255; 3]);
        // White clouds need no colors, and others no more than four thousand pixels.
        let colors = match sizes.len() as u32 {
            _ if is_white => None,
            0 | 1 => Some(whole),
            levels => Some(Self::picture(&source, 6.min(3 + levels))),
        };
        Ok(Some(Self {
            sizes: sizes.into_iter().rev().chain(smaller).collect(),
            colors,
        }))
    }
    // ANCHOR_END: read

    /// The whole picture of a level.
    fn picture(source: &TileSource, level: u32) -> Picture {
        let pixels = together::<_, 512>(level, |tile| {
            Some(Picture::dds(&source.read(tile)?)?.0.pixels)
        });
        let height = 512 * Tile::rows(level) as usize;
        Picture {
            width: 2 * height,
            height,
            pixels,
        }
    }

    // ANCHOR: opacity
    /// How opaque the clouds are at a place, in the axes that turn with them.
    pub fn opacity(&self, direction: DVec3) -> f64 {
        let Some(map) = self.sizes.first() else {
            return 0.0;
        };
        let place = Place::from(direction);
        let [width, height] =
            [4 * map.columns, 2 * map.columns].map(|size| size as f64);
        // The first pixel has its middle half a pixel from the edge.
        let x = (0.5 + place.longitude / TAU) * width - 0.5;
        let y = ((0.5 - place.latitude / PI) * height - 0.5).clamp(0.0, height - 1.0);
        let x = x.rem_euclid(width);
        let [right, down] = [x.fract(), y.fract()];
        let [left, top] = [x as usize, y as usize];
        let row = |y: usize| {
            map.pixel(left, y) * (1.0 - right) + map.pixel(left + 1, y) * right
        };
        row(top) * (1.0 - down) + row((top + 1).min(2 * map.columns - 1)) * down
    }
    // ANCHOR_END: opacity
}

#[cfg(test)]
mod tests {
    use orbiter_golden::assert_close;

    use super::*;

    const RADIUS: f64 = 6.371e6;

    const EARTH: Clouds = Clouds {
        altitude: 7e3,
        period: Some(2e6),
        through: 0.3,
    };

    #[test]
    fn clouds_come_from_the_file_of_a_planet() {
        let read =
            |text: &str| Clouds::from_config(&Config::parse(text), RADIUS).unwrap();
        let earth = "CloudAlt = 7e3 ; altitude\nCloudRotPeriod = 2e6\n\
                     CloudShadowDepth = 0.3\nMinCloudResolution = 1";
        assert_eq!(read(earth), Some(EARTH));
        let simple = read("MinCloudResolution = 1").unwrap();
        assert_eq!([simple.altitude, simple.through], [RADIUS / 1000.0, 1.0]);
        assert_eq!(simple.lead(51_983.6), 0.0);
        assert_eq!(read("CloudAlt = 7e3"), None);
    }

    #[test]
    fn they_go_around_in_their_period() {
        let days = 2e6 / 86_400.0;
        let gained = EARTH.lead(50_000.0 + days / 4.0) - EARTH.lead(50_000.0);
        assert_close(gained.rem_euclid(TAU), PI / 2.0, 1e-9);
    }

    #[test]
    fn a_shadow_lies_beside_its_cloud() {
        let place = DVec3::Y * RADIUS;
        assert_close(
            EARTH.crossing(RADIUS, place, DVec3::Y).y,
            RADIUS + 7e3,
            1e-15,
        );
        // 45 degrees high: as far away as it is high, and the Earth is a little round.
        let slanted = (DVec3::X + DVec3::Y).normalize();
        let crossing = EARTH.crossing(RADIUS, place, slanted);
        assert_close(crossing.length(), RADIUS + 7e3, 1e-15);
        assert!((crossing.x - 7e3).abs() < 10.0, "{}", crossing.x);
        // On the horizon: 300 kilometers.
        let level = EARTH.crossing(RADIUS, place, DVec3::X);
        assert_close(level.x, (7e3 * (2.0 * RADIUS + 7e3)).sqrt(), 1e-9);
    }

    /// A map with clouds only in the northeast.
    fn northeast() -> CloudMap {
        let pixels = (0..32).flat_map(|y| (0..64).map(move |x| (x, y)));
        let pixels = pixels
            .map(|(x, y)| [255, 255, 255, if x >= 32 && y < 16 { 200 } else { 0 }]);
        let picture = Picture {
            width: 64,
            height: 32,
            pixels: pixels.collect(),
        };
        CloudMap {
            sizes: vec![Shading::of(&picture)],
            colors: None,
        }
    }

    #[test]
    fn the_map_is_a_map() {
        let at = |longitude: f64, latitude: f64| {
            let place = Place {
                longitude: longitude.to_radians(),
                latitude: latitude.to_radians(),
                radius: 1.0,
            };
            northeast().opacity(place.into())
        };
        assert_close(at(90.0, 45.0), 200.0 / 255.0, 1e-12);
        assert_eq!(at(-90.0, 45.0), 0.0);
        assert_eq!(at(90.0, -45.0), 0.0);
        // Halfway over the edge.
        assert_close(at(0.0, 45.0), 100.0 / 255.0, 1e-9);
        assert_close(at(180.0, 45.0), 100.0 / 255.0, 1e-9);
        assert_close(at(-180.0, 45.0), 100.0 / 255.0, 1e-9);
    }
}
