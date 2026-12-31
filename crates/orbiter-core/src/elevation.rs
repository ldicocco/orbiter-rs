//! How high the ground is: tiles of heights, and what lies between their points.
//!
//! Port of: Src/Orbiter/elevmgr.cpp
//! Not ported: linear interpolation instead of the spline, and the hook with which a
//!   graphics client changes heights

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use glam::DVec3;

use crate::archive::TileSource;
use crate::config::Config;
use crate::files::{FileError, Installation};
use crate::frames::Place;
use crate::surroundings::Ground;
use crate::tiles::{Layer, Tile};

// ANCHOR: heights
/// The cells of a tile from one edge to the other. C++: `elev_grid`.
pub const CELLS: usize = 256;
/// Its points in one row: one more than cells, and one beyond each edge.
/// C++: `elev_stride`.
const STRIDE: usize = CELLS + 3;

/// The heights of the ground on a tile.
#[derive(Clone, Debug, PartialEq)]
pub struct Heights {
    /// Which tile this is.
    pub tile: Tile,
    /// So many meters are one step of the numbers.
    unit: f64,
    /// Row by row from the south, each row from the west.
    points: Vec<i16>,
}
// ANCHOR_END: heights

/// The numbers of a file `.elv`.
struct ElevationFile<'a> {
    /// 0, 8 or −16 bits.
    kind: i32,
    scale: f64,
    offset: f64,
    data: &'a [u8],
}

impl<'a> ElevationFile<'a> {
    // ANCHOR: file
    /// Reads the header. C++: `ELEVFILEHEADER`.
    fn new(bytes: &'a [u8]) -> Option<Self> {
        let int = |at| Some(i32::from_le_bytes(*bytes.get(at..)?.first_chunk()?));
        let real = |at| Some(f64::from_le_bytes(*bytes.get(at..)?.first_chunk()?));
        let stride = i32::try_from(STRIDE).ok()?;
        let is_right =
            bytes.starts_with(b"ELE\x01") && int(12)? == stride && int(16)? == stride;
        is_right.then_some(Self {
            kind: int(8)?,
            scale: real(28)?,
            offset: real(36)?,
            data: bytes.get(usize::try_from(int(4)?).ok()?..)?,
        })
    }

    /// The heights, in steps of `unit` meters, each with a sign whether it is the largest
    /// possible number. Among corrections, this number means "no change".
    /// C++: `LoadElevationTile`, `LoadElevationTile_mod`.
    fn points(&self, unit: f64) -> Option<Vec<(i16, bool)>> {
        const COUNT: usize = STRIDE * STRIDE;
        let offset = (self.offset / unit) as i16;
        // The original cuts the digits after the point off, and so do we.
        let height = |number: i16| {
            ((f64::from(number) * self.scale / unit) as i16).wrapping_add(offset)
        };
        Some(match self.kind {
            0 => vec![(offset, false); COUNT],
            8 => {
                let numbers = self.data.get(..COUNT)?.iter();
                numbers
                    .map(|&number| (height(number.into()), number == u8::MAX))
                    .collect()
            }
            -16 => {
                let (numbers, _) = self.data.get(..2 * COUNT)?.as_chunks();
                numbers
                    .iter()
                    .map(|&number| i16::from_le_bytes(number))
                    .map(|number| (height(number), number == i16::MAX))
                    .collect()
            }
            _ => return None,
        })
    }
    // ANCHOR_END: file
}

// ANCHOR: spline
/// A smooth curve through four points at −1, 0, 1 and 2: its height at `t` between 0
/// and 1, and its slope there.
pub fn spline([before, from, to, after]: [f64; 4], t: f64) -> [f64; 2] {
    let slope = to - before;
    let bend = 2.0 * before - 5.0 * from + 4.0 * to - after;
    let twist = -before + 3.0 * from - 3.0 * to + after;
    [
        0.5 * (2.0 * from + t * slope + t * t * bend + t * t * t * twist),
        0.5 * (slope + 2.0 * t * bend + 3.0 * t * t * twist),
    ]
}
// ANCHOR_END: spline

impl Heights {
    /// Reads a tile, and writes the corrections over it.
    fn new(
        tile: Tile,
        unit: f64,
        file: &[u8],
        corrections: Option<&[u8]>,
    ) -> Option<Self> {
        let points = ElevationFile::new(file)?.points(unit)?;
        let mut points: Vec<_> = points.into_iter().map(|(height, _)| height).collect();
        let changes =
            corrections.and_then(|file| ElevationFile::new(file)?.points(unit));
        for (point, change) in points.iter_mut().zip(changes.into_iter().flatten()) {
            if let (height, false) = change {
                *point = height;
            }
        }
        Some(Self { tile, unit, points })
    }

    /// The height of a point in meters. The points on the edges are 0 and 256; −1 and 257
    /// are one cell beyond them.
    pub fn point(&self, column: i32, row: i32) -> f64 {
        let last = STRIDE as i32 - 1;
        let [column, row] = [column, row].map(|index| (index + 1).clamp(0, last));
        let index = row as usize * STRIDE + column as usize;
        f64::from(self.points[index]) * self.unit
    }

    // ANCHOR: at
    /// The height at a place given in cells from the southwestern corner, and how it
    /// grows from cell to cell toward the east and the north, in meters.
    pub fn at(&self, [east, north]: [f64; 2]) -> [f64; 3] {
        let [column, row] = [east, north].map(|cells| cells.floor() as i32);
        let [t, s] = [east - f64::from(column), north - f64::from(row)];
        // Four curves from west to east, and one across them.
        let curves: [[f64; 2]; 4] = [-1, 0, 1, 2].map(|above| {
            let points =
                [-1, 0, 1, 2].map(|right| self.point(column + right, row + above));
            spline(points, t)
        });
        let [height, to_the_north] = spline(curves.map(|[height, _]| height), s);
        let [to_the_east, _] = spline(curves.map(|[_, slope]| slope), s);
        [height, to_the_east, to_the_north]
    }
    // ANCHOR_END: at

    /// Where a place is on the tile, in cells from its southwestern corner. The angles
    /// are in radians.
    fn cells(&self, longitude: f64, latitude: f64) -> [f64; 2] {
        let [west, south] = self.tile.southwest();
        let cells = CELLS as f64 / Tile::size(self.tile.level);
        [longitude.to_degrees() - west, latitude.to_degrees() - south]
            .map(|degrees| (degrees * cells).clamp(0.0, CELLS as f64))
    }

    // ANCHOR: ground
    /// The ground at a place on this tile, given in radians, of a body with this radius.
    pub fn ground(&self, place: Place, radius: f64) -> Ground {
        let [height, to_the_east, to_the_north] =
            self.at(self.cells(place.longitude, place.latitude));
        // The size of a cell in meters.
        let cell = (Tile::size(self.tile.level) / CELLS as f64).to_radians() * radius;
        let width = cell * place.latitude.cos().max(1e-6);
        // DIVERGES: the original mixes the slopes of the four corners, and forgets that
        // one step of the numbers is half a meter. Its slopes are twice as steep.
        let normal = DVec3::new(-to_the_east / width, 1.0, -to_the_north / cell);
        Ground {
            elevation: height,
            normal: normal.normalize(),
        }
    }
    // ANCHOR_END: ground
}

// ANCHOR: relief
/// The heights of a whole body, read when they are needed. C++: `ElevationManager`.
#[derive(Debug)]
pub struct Relief {
    /// The mean radius of the body, in meters.
    radius: f64,
    /// All heights are rounded to so many meters. C++: `elev_res`.
    unit: f64,
    /// No mountain is higher than this, in meters.
    highest: f64,
    /// The finest level of tiles that is used. C++: `maxlvl`.
    finest: u32,
    heights: TileSource,
    corrections: TileSource,
    /// The tiles that were used last, the newest first, each with the tile for which
    /// somebody asked.
    recent: Mutex<VecDeque<(Tile, Arc<Heights>)>>,
}
// ANCHOR_END: relief

impl Relief {
    /// How many tiles are kept.
    const KEPT: usize = 64;

    /// The heights of a body, or `None` if there are none.
    pub fn open(
        orbiter: &Installation,
        planet: &str,
        radius: f64,
    ) -> Result<Option<Self>, FileError> {
        let heights = TileSource::open(orbiter, planet, Layer::Elev);
        if heights.is_empty() {
            return Ok(None);
        }
        let file = orbiter.read(&format!("Config/{planet}.cfg"))?;
        let config = Config::parse(&file.text);
        let number = |key, otherwise| {
            let number = config.number(key).map_err(|mistake| file.wrong(mistake));
            number.map(|number| number.unwrap_or(otherwise))
        };
        let unit = number("ElevationResolution", 1.0)?;
        // Small bodies are far from round, and their files do not say how far.
        let highest = number("MaxElevation", radius / 10.0)?;
        // The pictures of the ground are three levels finer than the heights.
        let finest = number("MaxPatchResolution", 8.0)? as u32;
        Ok(Some(Self {
            radius,
            unit,
            highest,
            finest: finest.saturating_sub(3).max(4),
            heights,
            corrections: TileSource::open(orbiter, planet, Layer::ElevMod),
            recent: Mutex::default(),
        }))
    }

    /// The altitude that no mountain reaches, in meters.
    pub fn highest(&self) -> f64 {
        self.highest
    }

    // ANCHOR: level
    /// The level of the heights that a ship needs at an altitude in meters.
    /// C++: `SurfParam::Set`.
    pub fn level(&self, altitude: f64) -> u32 {
        let finest_picture = 32.0 - altitude.max(100.0).log2();
        (finest_picture as u32)
            .saturating_sub(3)
            .clamp(4, self.finest)
    }
    // ANCHOR_END: level

    // ANCHOR: tile
    /// The heights of a tile, or of the smallest tile around it that exists.
    pub fn around(&self, wanted: Tile) -> Option<Arc<Heights>> {
        let mut recent = self.recent.lock().unwrap_or_else(PoisonError::into_inner);
        let known = recent.iter().position(|(asked, _)| *asked == wanted);
        let heights = match known.and_then(|index| recent.remove(index)) {
            Some((_, heights)) => heights,
            // To look for it in the file takes longer than all the rest.
            None => {
                let mut around = wanted.ancestors();
                let tile = around.find(|&tile| self.heights.has(tile))?;
                let mut others = recent.iter().map(|(_, heights)| heights);
                match others.find(|heights| heights.tile == tile) {
                    Some(heights) => Arc::clone(heights),
                    None => Arc::new(self.read(tile)?),
                }
            }
        };
        recent.push_front((wanted, Arc::clone(&heights)));
        recent.truncate(Self::KEPT);
        Some(heights)
    }

    /// The heights for the picture of a tile. A picture has twice as many points as a
    /// tile of heights, and four of them are enough for a cell of the ground.
    pub fn below(&self, picture: Tile) -> Option<Arc<Heights>> {
        let wanted = picture.level.saturating_sub(3).max(4);
        self.around(picture.ancestors().find(|tile| tile.level <= wanted)?)
    }

    /// Whether there are heights for just this picture.
    pub fn is_made_for(&self, picture: Tile) -> bool {
        let tile = picture.ancestors().nth(3);
        tile.is_some_and(|tile| self.heights.has(tile))
    }

    /// Reads a tile, without remembering it.
    fn read(&self, tile: Tile) -> Option<Heights> {
        let corrections = self.corrections.read(tile);
        Heights::new(
            tile,
            self.unit,
            &self.heights.read(tile)?,
            corrections.as_deref(),
        )
    }
    // ANCHOR_END: tile

    // ANCHOR: find
    /// The ground at a place, as exactly as a ship at this altitude needs it.
    /// C++: `ElevationManager::Elevation`.
    pub fn ground(&self, place: Place, altitude: f64) -> Ground {
        let [longitude, latitude] =
            [place.longitude, place.latitude].map(f64::to_degrees);
        let tile = Tile::at(longitude, latitude, self.level(altitude));
        self.around(tile).map_or_else(Ground::default, |heights| {
            heights.ground(place, self.radius)
        })
    }
    // ANCHOR_END: find

    /// The height of the ground at a place, in meters above the usual radius, as
    /// exactly as somebody needs it who stands there.
    pub fn height(&self, place: Place) -> f64 {
        self.ground(place, 0.0).elevation
    }
}

/// A relief is the same only as itself: nobody compares all its heights.
impl PartialEq for Relief {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

#[cfg(test)]
mod tests {
    use orbiter_golden::{cases, number, section};

    use super::*;

    /// A tile whose height grows by 3 steps per cell to the east, and by 2 to the north.
    fn slope() -> Heights {
        let points = (0..STRIDE).flat_map(|row| {
            (0..STRIDE).map(move |column| (3 * column + 2 * row) as i16)
        });
        Heights {
            tile: Tile::at(-80.7, 28.6, 12),
            unit: 0.5,
            points: points.collect(),
        }
    }

    // ANCHOR: test_slope
    #[test]
    fn a_plane_stays_a_plane() {
        let heights = slope();
        for place in [[0.0, 0.0], [17.25, 100.5], [255.9, 0.1], [256.0, 256.0]] {
            let [height, east, north] = heights.at(place);
            let expected = 0.5 * (3.0 * (place[0] + 1.0) + 2.0 * (place[1] + 1.0));
            assert!((height - expected).abs() < 1e-9, "{height}");
            assert!((east - 1.5).abs() < 1e-9 && (north - 1.0).abs() < 1e-9);
        }
    }
    // ANCHOR_END: test_slope

    // ANCHOR: test_golden
    /// The oracle has this tile, too.
    fn invented() -> Heights {
        let point = |row: usize, column: usize| {
            ((row * row * 7 + column * 13 + row * column * 3) % 401) as i16 - 200
        };
        let points = (0..STRIDE)
            .flat_map(|row| (0..STRIDE).map(move |column| point(row, column)));
        Heights {
            tile: Tile {
                level: 12,
                row: 87,
                column: 141,
            },
            unit: 0.5,
            points: points.collect(),
        }
    }

    #[test]
    fn heights_are_the_originals() {
        const RADIUS: f64 = 6.371e6;
        let heights = invented();
        for case in cases(&section("flight", "heights")) {
            let place = Place {
                longitude: number(&case["longitude"]),
                latitude: number(&case["latitude"]),
                radius: RADIUS,
            };
            let ground = heights.ground(place, RADIUS);
            let golden = number(&case["height"]);
            assert!((ground.elevation - golden).abs() < 1e-6, "{golden}");
        }
    }
    // ANCHOR_END: test_golden

    #[test]
    fn a_curve_goes_through_its_points() {
        let points = [3.0, -1.0, 4.0, 1.0];
        assert_eq!(spline(points, 0.0), [-1.0, 0.5]);
        let [end, slope] = spline(points, 1.0);
        assert!((end - 4.0).abs() < 1e-12 && (slope - 1.0).abs() < 1e-12);
        // The slope is the change of the height.
        let [low, high] = [0.4999, 0.5001].map(|t| spline(points, t)[0]);
        assert!(((high - low) / 0.0002 - spline(points, 0.5)[1]).abs() < 1e-6);
    }

    #[test]
    fn a_file_is_read() {
        let mut file = b"ELE\x01".to_vec();
        for number in [100, 8, 259, 259, 1, 1] {
            file.extend(i32::to_le_bytes(number));
        }
        file.extend([2.0, 100.0].into_iter().flat_map(f64::to_le_bytes));
        file.resize(100, 0);
        file.extend((0..STRIDE * STRIDE).map(|index| if index == 5 { 255 } else { 7 }));
        let tile = Tile::at(0.0, 0.0, 6);
        let heights = Heights::new(tile, 0.5, &file, None).unwrap();
        assert_eq!(heights.point(0, 0), 114.0);
        // As a correction, the point 5 changes nothing.
        let mut flat = file[..100].to_vec();
        flat[8] = 0;
        let changed = Heights::new(tile, 0.5, &flat, Some(&file)).unwrap();
        assert_eq!([changed.point(3, -1), changed.point(4, -1)], [114.0, 100.0]);
        assert!(Heights::new(tile, 0.5, &file[..90], None).is_none());
    }
}
