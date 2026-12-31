//! Lists of places with names: cities, craters, landed probes.
//!
//! Port of: Src/Orbiter/Planet.cpp
//! Not ported: the shapes and sizes of the marks; the newer lists in `Label.tree`,
//!   which the original's installation does not bring along; marks in the sky

use crate::files::{FileError, Installation};

// ANCHOR: list
/// One file, such as `Config/Earth/Marker/City.mkr`.
/// C++: `oapi::GraphicsClient::LABELLIST`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarkerList {
    /// The name of the file, without its ending.
    pub name: String,
    /// Whether its marks can be seen before anybody has chosen anything.
    pub is_on: bool,
    /// The number of its color, from 0 to 5.
    pub color: usize,
    /// The marks, in the order of the file.
    pub marks: Vec<Marker>,
}

/// A place with a name. C++: `LABELSPEC`.
#[derive(Clone, Debug, PartialEq)]
pub struct Marker {
    /// The longitude and the latitude, in degrees.
    pub location: [f64; 2],
    /// Its name.
    pub name: String,
}
// ANCHOR_END: list

// ANCHOR: read
impl MarkerList {
    /// Reads the text of a file. A line that says no place is skipped, as in the original.
    pub fn read(name: &str, text: &str) -> Self {
        let mut list = Self {
            name: name.to_owned(),
            color: 1,
            ..Self::default()
        };
        // A comment begins with a semicolon.
        let lines = text
            .lines()
            .map(|line| line.split(';').next().unwrap_or(line));
        let (head, data): (Vec<_>, Vec<_>) =
            lines.partition(|line| !line.contains(':'));
        for line in head {
            let mut words = line.split_whitespace();
            let [Some(key), Some(value)] = [words.next(), words.next()] else {
                continue;
            };
            if key.eq_ignore_ascii_case("InitialState") {
                list.is_on = value.eq_ignore_ascii_case("on");
            } else if key.eq_ignore_ascii_case("ColourIdx") {
                list.color = value
                    .parse()
                    .map_or(1, |color: i32| color.clamp(0, 5) as usize);
            }
        }
        list.marks = data.into_iter().filter_map(marker).collect();
        list
    }

    /// Reads all lists of a body. C++: `Planet::ScanLabelLists`.
    pub fn all(orbiter: &Installation, body: &str) -> Result<Vec<Self>, FileError> {
        let folder = format!("Config/{body}/Marker");
        let files = orbiter.names(&folder, "mkr").into_iter();
        let lists = files.map(|name| {
            let file = orbiter.read(&format!("{folder}/{name}"))?;
            let name = name
                .rsplit_once('.')
                .map_or(name.as_str(), |(name, _)| name);
            Ok(Self::read(name, &file.text))
        });
        lists.collect()
    }
}

/// A line such as `121.45806  31.22222 : Shanghai`.
fn marker(line: &str) -> Option<Marker> {
    let mut parts = line.split(':');
    let mut numbers = parts.next()?.split_whitespace();
    let mut number = || numbers.next()?.parse::<f64>().ok();
    let location = [number()?, number()?];
    let name = parts.next()?.trim().to_owned();
    Some(Marker { location, name })
}
// ANCHOR_END: read

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn a_list_has_a_head_and_places() {
        let text = "; Landing points\r\nBEGIN_HEADER\r\nInitialState on\r\n\
            ColourIdx 2\r\nEND_HEADER\r\n\r\nBEGIN_DATA\r\n\r\n\
            -69.2 +31.01  : Venera 9 lander  ; from a map\r\n\
            nowhere : else\r\n\
            +170 -10 : Cassini-Huygens : Huygens lander\r\n";
        let list = MarkerList::read("Probes", text);
        assert!(list.is_on);
        assert_eq!((list.name.as_str(), list.color), ("Probes", 2));
        let marker = |location, name: &str| Marker {
            location,
            name: name.to_owned(),
        };
        let expected = [
            marker([-69.2, 31.01], "Venera 9 lander"),
            marker([170.0, -10.0], "Cassini-Huygens"),
        ];
        assert_eq!(list.marks, expected);
        // Capitals do not matter, and a color that does not exist is the nearest one.
        let list = MarkerList::read("", "INITIALSTATE On\ncolouridx -3\n");
        assert_eq!((list.is_on, list.color), (true, 0));
    }

    #[test]
    #[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
    fn the_original_knows_many_places() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let orbiter = Installation::new(data);
        let count = |body| {
            let lists = MarkerList::all(&orbiter, body).expect("lists");
            let marks: usize = lists.iter().map(|list| list.marks.len()).sum();
            (lists.len(), marks)
        };
        assert_eq!(count("Earth"), (1, 496));
        assert_eq!(count("Moon"), (0, 0));
        assert_eq!(count("Venus").0, 23);
        let cities = MarkerList::all(&orbiter, "Earth").expect("a list");
        let berlin = cities[0].marks.iter().find(|city| city.name == "Berlin");
        let [longitude, latitude] = berlin.expect("a city").location;
        assert!((longitude - 13.41).abs() < 0.05 && (latitude - 52.52).abs() < 0.05);
    }
}
