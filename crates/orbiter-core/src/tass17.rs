//! The eight large moons of Saturn, after the theory TASS 1.7 of A. Vienne and L. Duriez
//! (1995, with Hyperion 1997).
//!
//! Port of: Src/Celbody/Satsat/Tass17.cpp, Src/Celbody/Satsat/Satsat.cpp
//! Not ported: the way from Saturn to the barycenter, which follows from the masses of the
//!   moons; `edered`, which is an [`Orbit`]

use glam::{DQuat, DVec2, DVec3};

use crate::config::Mistake;
use crate::constants::{ASTRONOMICAL_UNIT, DAY};
use crate::elements::{Elements, Orbit};
use crate::ephemeris::Ephemeris;
use crate::files::{FileError, Installation};
use crate::frames::turn;
use crate::gravity::StateVector;
use crate::table::Table;

/// The date from which the theory counts years, as a Modified Julian Date.
const EPOCH: f64 = 44_239.5;
/// Days in a Julian year.
const YEAR: f64 = 365.25;
const MOONS: [&str; 8] = [
    "Mimas",
    "Enceladus",
    "Tethys",
    "Dione",
    "Rhea",
    "Titan",
    "Hyperion",
    "Iapetus",
];
const HYPERION: usize = 6;

// ANCHOR: wave
/// One oscillation.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Wave {
    size: f64,
    start: f64,
    rate: f64,
    /// How often the angle contains the slow part of the longitude of each moon.
    multiples: [f64; 8],
}

/// A sum of oscillations.
#[derive(Clone, Debug, Default, PartialEq)]
struct Series(Vec<Wave>);

impl Series {
    /// The sums of the cosines and of the sines.
    fn at(&self, t: f64, slow: &[f64; 8]) -> DVec2 {
        let waves = self.0.iter().map(|wave| {
            let others: f64 = wave.multiples.iter().zip(slow).map(|(n, l)| n * l).sum();
            wave.size * DVec2::from_angle(wave.start + wave.rate * t + others)
        });
        waves.sum()
    }
}
// ANCHOR_END: wave

// ANCHOR: tass
/// The path of a moon around Saturn: an ellipse whose six numbers oscillate.
#[derive(Clone, Debug, PartialEq)]
pub struct Tass17 {
    /// The gravitational parameter of Saturn and the moon, in m³/s².
    mu: f64,
    /// The mean motion in radians per year, and its relative changes.
    mean_motion: f64,
    motion: Series,
    /// The mean longitude at the epoch, its rate, and its changes.
    mean_longitude: [f64; 2],
    longitude: Series,
    /// The eccentricity with the direction of the periapsis, as an arrow in the plane.
    eccentricity: Series,
    /// The sine of half the inclination with the direction of the node.
    inclination: Series,
    /// The slow parts of the longitudes of all the moons.
    slow: [Series; 8],
    /// The turn from Saturn's equator, of about 1980, to the ecliptic.
    equator: DQuat,
}
// ANCHOR_END: tass

impl Tass17 {
    // ANCHOR: parse
    /// Reads the series of a moon, 0 for Mimas to 7 for Iapetus. C++: `ReadData`.
    pub fn parse(text: &str, moon: usize) -> Result<Self, Mistake> {
        let mut table = Table::new(text);
        let [gauss, sun, tilt, node] = table.numbers()?;
        // How many times Saturn's mass contains those of the moons and of the Sun.
        let shares: [f64; 9] = table.numbers()?;
        let motions: [f64; 9] = table.numbers()?;

        let mut slow: [Series; 8] = Default::default();
        let mut found = None;
        for index in (0..MOONS.len()).filter(|&index| index != HYPERION) {
            let mut series: [Series; 4] = Default::default();
            let mut longitude = [0.0; 2];
            for series in &mut series {
                let _moon: usize = table.number()?;
                let element: usize = table.number()?;
                let long_waves: usize = table.number()?;
                let count: usize = table.number()?;
                if element == 2 {
                    let _: usize = table.number()?;
                    longitude = table.numbers()?;
                }
                *series = waves(&mut table, count, true)?;
                if element == 2 {
                    slow[index].0.extend(series.0.iter().take(long_waves));
                }
            }
            if index == moon {
                found = Some((longitude, series));
            }
        }
        let (mean_longitude, series) = match found {
            Some(found) => found,
            None => hyperion(&mut table)?,
        };
        let [motion, longitude, eccentricity, inclination] = series;
        Ok(Self {
            // Gauss's constant is the square root of the Sun's pull, in units of days and
            // of the astronomical unit.
            mu: gauss.powi(2) / sun
                * (1.0 / shares[moon] + 1.0)
                * ASTRONOMICAL_UNIT.powi(3)
                / DAY.powi(2),
            mean_motion: motions[moon] * YEAR,
            motion,
            mean_longitude,
            longitude,
            eccentricity,
            inclination,
            slow,
            equator: turn(DVec3::Y * node.to_radians())
                * turn(DVec3::X * tilt.to_radians()),
        })
    }
    // ANCHOR_END: parse

    /// Reads the theory of a moon from an installation, if it is one of the eight.
    pub fn read(
        installation: &Installation,
        moon: &str,
    ) -> Result<Option<Self>, FileError> {
        let Some(moon) = MOONS.iter().position(|&name| name == moon) else {
            return Ok(None);
        };
        let file = installation.read("Config/Saturn/Data/tass17.dat")?;
        Self::parse(&file.text, moon)
            .map(Some)
            .map_err(|mistake| file.wrong(mistake))
    }

    /// The number of oscillations.
    pub fn len(&self) -> usize {
        [
            &self.motion,
            &self.longitude,
            &self.eccentricity,
            &self.inclination,
        ]
        .map(|series| series.0.len())
        .iter()
        .sum()
    }

    /// Whether there is nothing to add up.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Reads `count` waves, with their numbers and multiples or without.
fn waves(table: &mut Table, count: usize, is_long: bool) -> Result<Series, Mistake> {
    let waves = (0..count).map(|_| {
        if is_long {
            let _: usize = table.number()?;
        }
        let [size, start, rate] = table.numbers()?;
        Ok(Wave {
            size,
            start,
            rate,
            multiples: if is_long { table.numbers()? } else { [0.0; 8] },
        })
    });
    waves.collect::<Result<_, _>>().map(Series)
}

/// Reads the series of Hyperion, which count days from another date. C++: `lithyp`.
fn hyperion(table: &mut Table) -> Result<([f64; 2], [Series; 4]), Mistake> {
    let [epoch, motion] = table.numbers()?;
    // The days between the two dates; that of the file is a Julian Date.
    let days = EPOCH + 2_400_000.5 - epoch;
    let mut longitude = [motion * days, motion * YEAR];
    let mut series: [Series; 4] = Default::default();
    for (index, series) in series.iter_mut().enumerate() {
        let count: usize = table.number()?;
        let constant = if index < 2 { table.number()? } else { 0.0 };
        *series = waves(table, count, false)?;
        for wave in &mut series.0 {
            wave.start += wave.rate * days;
            wave.rate *= YEAR;
        }
        if index == 1 {
            longitude[0] += constant;
        } else if constant != 0.0 {
            series.0.push(Wave {
                size: constant,
                start: 0.0,
                rate: 0.0,
                multiples: [0.0; 8],
            });
        }
    }
    Ok((longitude, series))
}

// ANCHOR: state
impl Ephemeris for Tass17 {
    /// C++: `posired`, `calclon`, `calcelem`, `elemhyp`.
    fn state_at(&self, date: f64) -> StateVector {
        let t = (date - EPOCH) / YEAR;
        let slow = self.slow.each_ref().map(|series| series.at(t, &[0.0; 8]).y);
        let motion = self.mean_motion * (1.0 + self.motion.at(t, &slow).x);
        let mean_motion = motion / (YEAR * DAY);
        let [start, rate] = self.mean_longitude;
        let eccentricity = self.eccentricity.at(t, &slow);
        let inclination = self.inclination.at(t, &slow);
        let elements = Elements {
            semi_major_axis: (self.mu / mean_motion.powi(2)).cbrt(),
            eccentricity: eccentricity.length(),
            inclination: 2.0 * inclination.length().asin(),
            node: inclination.to_angle(),
            periapsis: eccentricity.to_angle(),
            mean_longitude: start + rate * t + self.longitude.at(t, &slow).y,
        };
        self.equator * Orbit::new(elements, self.mu).state_at(0.0)
    }
}
// ANCHOR_END: state

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_with_a_wrong_count_does_not_stop_the_program() {
        // The first series is that of the longitude (2). It promises three slow waves and
        // has none.
        let numbers = "1 ".repeat(22) + "1 2 3 0 0 0.5 0.1 " + &"0 ".repeat(200);
        let mimas = Tass17::parse(&numbers, 0).expect("numbers");
        assert!(mimas.is_empty());
        assert_eq!(mimas.mean_longitude, [0.5, 0.1]);
    }
}
