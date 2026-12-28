//! The tiles of a planet: their numbers, their places and their files.
//!
//! Port of: Src/Orbiter/elevmgr.cpp (numbering and paths)
//! New: the conversion of names from before 2016.

// ANCHOR: tile
/// A tile of level 4 or higher.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Tile {
    /// 4 for the first level that divides the planet.
    pub level: u32,
    /// Counted from the north pole.
    pub row: u32,
    /// Counted from 180° west.
    pub column: u32,
}

impl Tile {
    /// The height and the width of the tiles of a level, in degrees.
    pub fn size(level: u32) -> f64 {
        180.0 / f64::from(Self::rows(level))
    }

    /// The number of rows of a level. There are twice as many columns.
    pub fn rows(level: u32) -> u32 {
        1 << (level - 4)
    }

    /// The tile that contains a place, given in degrees.
    pub fn at(longitude: f64, latitude: f64, level: u32) -> Self {
        let size = Self::size(level);
        let last = Self::rows(level) - 1;
        Self {
            level,
            // The south pole and 180° east belong to the last tile.
            row: (((90.0 - latitude) / size) as u32).min(last),
            column: (((longitude + 180.0) / size) as u32).min(2 * last + 1),
        }
    }

    /// The longitude of the western and the latitude of the southern edge, in degrees.
    pub fn southwest(self) -> [f64; 2] {
        let size = Self::size(self.level);
        [
            f64::from(self.column) * size - 180.0,
            90.0 - f64::from(self.row + 1) * size,
        ]
    }

    /// Northwest, northeast, southwest, southeast: the order in the archives.
    pub fn children(self) -> [Self; 4] {
        [(0, 0), (0, 1), (1, 0), (1, 1)].map(|(south, east)| Self {
            level: self.level + 1,
            row: 2 * self.row + south,
            column: 2 * self.column + east,
        })
    }

    /// The path of its file below the folder of a layer, without the extension.
    pub fn path(self) -> String {
        format!("{:02}/{:06}/{:06}", self.level, self.row, self.column)
    }
}
// ANCHOR_END: tile

impl Tile {
    // ANCHOR: legacy
    /// The tile that was called `<Planet>_<resolution>_<W|E>xxxx_<N|S>yyyy` before 2016.
    /// West and south are negative here; the numbers in the south begin with 1.
    pub fn from_old_name(resolution: u32, east: i32, north: i32) -> Option<Self> {
        let half = 1i32 << (resolution + 7);
        Some(Self {
            level: resolution + 12,
            row: u32::try_from(half - 1 - north).ok()?,
            column: u32::try_from(2 * half + east).ok()?,
        })
    }
    // ANCHOR_END: legacy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places() {
        let tile = Tile::at(-95.0, 30.0, 8);
        assert_eq!([tile.row, tile.column], [5, 7]);
        assert_eq!(tile.southwest(), [-101.25, 22.5]);
        assert_eq!(tile.path(), "08/000005/000007");
        assert_eq!(Tile::at(180.0, -90.0, 6).path(), "06/000003/000007");
    }

    #[test]
    fn children_cover_their_parent() {
        let tile = Tile::at(-80.65, 28.58, 9);
        let child = Tile::at(-80.65, 28.58, 10);
        assert!(tile.children().contains(&child));
    }

    /// The old name of a tile at Cape Canaveral.
    #[test]
    fn old_names() {
        let tile = Tile::from_old_name(2, -462, 161);
        let place = tile.map(Tile::southwest);
        assert!(place.is_some_and(|[west, south]| {
            (west + 81.2).abs() < 0.1 && (south - 28.3).abs() < 0.1
        }));
    }
}
