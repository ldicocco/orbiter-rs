//! The figures that people see in the stars: lines and names.
//!
//! Port of: Src/Orbiter/CelSphereAPI.cpp
//! Not ported: the borders of the constellations; lists of markers; the drawing

use glam::DVec3;

use crate::frames::Place;

// ANCHOR: constellations
/// The constellations of the original, `const_lines.bin` and `const_labels.bin`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Constellations {
    /// The two ends of every line, as directions in the frame of the ecliptic.
    pub lines: Vec<[DVec3; 2]>,
    /// The names, and where to write them.
    pub names: Vec<(DVec3, String)>,
}

/// The direction to a longitude and a latitude in radians.
fn direction([longitude, latitude]: [f64; 2]) -> DVec3 {
    let place = Place {
        longitude,
        latitude,
        radius: 1.0,
    };
    place.into()
}

impl Constellations {
    /// Reads the contents of the two files.
    /// C++: `CelestialSphere::LoadConstellationLineData`,
    /// `CelestialSphere::LoadConstellationLabels`.
    pub fn read(lines: &[u8], names: &[u8]) -> Self {
        // Two longitudes with their latitudes.
        let (numbers, _) = lines.as_chunks::<4>();
        let numbers: Vec<_> = numbers
            .iter()
            .map(|bytes| f64::from(f32::from_le_bytes(*bytes)))
            .collect();
        let (lines, _) = numbers.as_chunks::<4>();
        let names = std::iter::successors(name(names), |(_, rest)| name(rest));
        Self {
            lines: lines
                .iter()
                .map(|[a, b, c, d]| [direction([*a, *b]), direction([*c, *d])])
                .collect(),
            names: names.map(|(name, _)| name).collect(),
        }
    }
}

/// One name and the rest of the file: two numbers, three letters for short, the length
/// of the name and the name.
fn name(bytes: &[u8]) -> Option<((DVec3, String), &[u8])> {
    let (longitude, bytes) = bytes.split_first_chunk()?;
    let (latitude, bytes) = bytes.split_first_chunk()?;
    let (_short, bytes) = bytes.split_at_checked(3)?;
    let (length, bytes) = bytes.split_first_chunk()?;
    let length = usize::try_from(i32::from_le_bytes(*length)).ok()?;
    let (name, rest) = bytes.split_at_checked(length)?;
    let place =
        direction([longitude, latitude].map(|number| f64::from_le_bytes(*number)));
    Some(((place, String::from_utf8_lossy(name).into_owned()), rest))
}
// ANCHOR_END: constellations

#[cfg(test)]
mod tests {
    use orbiter_golden::assert_near;

    use super::*;

    #[test]
    fn lines_and_names_are_directions() {
        let lines: Vec<u8> = [0.0_f32, 0.0, std::f32::consts::FRAC_PI_2, 0.0]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        let mut names = Vec::new();
        for (latitude, name) in [(0.0_f64, "Virgo"), (1.0, "Draco")] {
            names.extend(0_f64.to_le_bytes());
            names.extend(latitude.to_le_bytes());
            names.extend(b"abc");
            names.extend(5_i32.to_le_bytes());
            names.extend(name.as_bytes());
        }
        // A file that ends in the middle of a name.
        names.extend([0; 7]);
        let read = Constellations::read(&lines, &names);
        let [[from, to]] = read.lines[..] else {
            panic!("one line")
        };
        assert_near(from, [1.0, 0.0, 0.0], 1e-7);
        assert_near(to, [0.0, 0.0, 1.0], 1e-7);
        let [(place, virgo), (_, draco)] = &read.names[..] else {
            panic!("two names")
        };
        assert_eq!([virgo, draco], ["Virgo", "Draco"]);
        assert_near(*place, [1.0, 0.0, 0.0], 1e-15);
    }
}
