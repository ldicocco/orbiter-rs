//! What an installation knows about the ground of a body for the instruments: the lines
//! of its map, and the radio beacons.
//!
//! Port of: Src/Orbiter/VectorMap.cpp, Src/Orbiter/Planet.cpp
//! Not ported: the sets of markers in `Config/<Body>/Marker`

use std::fmt;

use crate::config::{Config, Mistake, Problem};
use crate::files::{FileError, Installation};
use crate::stations::Beacon;

// ANCHOR: atlas
/// The maps of a body. Most bodies have none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Atlas {
    /// The lines between land and sea.
    pub coasts: Outlines,
    /// The edges of craters, mountains and dark plains.
    pub contours: Outlines,
    /// The beacons, except those in the files of the bases.
    pub beacons: Vec<Beacon>,
}

/// Lines on a map. A point is a longitude and a latitude, in degrees. C++: `PolyLineSet`.
#[derive(Clone, Default, PartialEq)]
pub struct Outlines(pub Vec<Vec<[f64; 2]>>);

/// Nobody wants to read all points.
impl fmt::Debug for Outlines {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Outlines({} lines)", self.0.len())
    }
}

impl Atlas {
    /// Reads the maps of a body. What is not there is missing on the map, too.
    /// C++: `VectorMap::SetCBody`.
    pub fn read(orbiter: &Installation, body: &str) -> Result<Self, FileError> {
        let outlines = |name| {
            // Without a file the map has no such lines.
            let Ok(file) = orbiter.read(&format!("Config/{body}/Data/{name}.vec"))
            else {
                return Ok(Outlines::default());
            };
            Outlines::read(&file.text).map_err(|mistake| file.wrong(mistake))
        };
        let own = orbiter.read(&format!("Config/{body}.cfg"))?;
        let beacons = Beacon::read(&Config::parse(&own.text));
        Ok(Self {
            coasts: outlines("coast")?,
            contours: outlines("contour")?,
            beacons: beacons.map_err(|mistake| own.wrong(mistake))?,
        })
    }
}

impl Outlines {
    /// Reads a file: how many points and how many lines there are, and then for every
    /// line the number of its points and the points themselves. C++:
    /// `PolyLineSet::Load`.
    pub fn read(text: &str) -> Result<Self, Mistake> {
        let config = Config::parse(text);
        // The two numbers at the beginning say only how much memory is needed.
        let mut rows = config.items().skip(2).map(|item| item.line.content());
        let mut lines = Vec::new();
        while let Some(row) = rows.next() {
            let count = row.number()? as usize;
            let points = rows.by_ref().take(count).map(|row| row.numbers());
            let points: Vec<_> = points.collect::<Result<_, _>>()?;
            if points.len() < count {
                return Err(row.mistake(Problem::Numbers {
                    wanted: count,
                    found: points.len(),
                }));
            }
            lines.push(points);
        }
        Ok(Self(lines))
    }
}
// ANCHOR_END: atlas

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_has_lines_of_points() {
        let text = "5 ; total number of vertices\n2 ; number of segments\n\
                    2\n-180.0 -83.83\n-178.0 -84.33\n3\n1 2\n3 4\n5 6\n";
        let Outlines(lines) = Outlines::read(text).unwrap();
        assert_eq!(
            lines,
            [
                vec![[-180.0, -83.83], [-178.0, -84.33]],
                vec![[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]]
            ]
        );
        let mistake = Outlines::read("3\n1\n3\n1 2\n3\n5 6\n").unwrap_err();
        assert_eq!(mistake.line, 5);
        let mistake = Outlines::read("3\n1\n3\n1 2\n").unwrap_err();
        assert_eq!(mistake.line, 3);
    }
}
