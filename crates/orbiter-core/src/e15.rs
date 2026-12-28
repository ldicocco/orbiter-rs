//! The four large moons of Jupiter, after the theory E15 of J. H. Lieske.
//!
//! Port of: Src/Celbody/Galsat/Lieske.cpp, Src/Celbody/Galsat/Galsat.cpp
//! Not ported: `barcor`, the way from Jupiter to the barycenter, which follows from the
//!   masses of the moons

use glam::{DQuat, DVec2, DVec3};

use crate::config::Mistake;
use crate::constants::{ASTRONOMICAL_UNIT, DAY};
use crate::ephemeris::Ephemeris;
use crate::files::{FileError, Installation};
use crate::frames::turn;
use crate::gravity::StateVector;
use crate::table::Table;

/// The date from which the theory counts days, as a Modified Julian Date.
const EPOCH: f64 = 43_000.0;
const MOONS: [&str; 4] = ["Io", "Europa", "Ganymede", "Callisto"];
/// How many waves the file has for each moon: in distance, latitude and longitude.
const SIZES: [[usize; 3]; 4] = [[10, 7, 41], [24, 11, 66], [31, 13, 75], [49, 18, 89]];

/// An angle that grows evenly, in radians and radians per day.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Angle {
    start: f64,
    rate: f64,
}

impl Angle {
    fn at(self, t: f64) -> f64 {
        self.start + self.rate * t
    }

    /// A sum of multiples of angles.
    fn sum<const N: usize>(parts: [(f64, Self); N]) -> Self {
        Self {
            start: parts.iter().map(|(n, angle)| n * angle.start).sum(),
            rate: parts.iter().map(|(n, angle)| n * angle.rate).sum(),
        }
    }
}

// ANCHOR: wave
/// One oscillation.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Wave {
    size: f64,
    angle: Angle,
    /// How often the angle contains the place of Jupiter on its ellipse, which Saturn
    /// disturbs.
    jupiter: f64,
}

/// A sum of oscillations.
#[derive(Clone, Debug, PartialEq)]
struct Series(Vec<Wave>);

impl Series {
    /// The sums of the cosines and of the sines, and their rates of change.
    fn at(&self, t: f64, disturbance: f64) -> [DVec2; 2] {
        self.0.iter().fold([DVec2::ZERO; 2], |[sum, rate], wave| {
            let angle = wave.angle.at(t) + wave.jupiter * disturbance;
            let value = wave.size * DVec2::from_angle(angle);
            [sum + value, rate + wave.angle.rate * value.perp()]
        })
    }
}
// ANCHOR_END: wave

/// The path of a moon around Jupiter.
#[derive(Clone, Debug, PartialEq)]
pub struct E15 {
    /// The mean distance, in astronomical units.
    mean_distance: f64,
    /// The mean longitude, and the direction from which it counts.
    mean_longitude: Angle,
    origin: Angle,
    distance: Series,
    latitude: Series,
    longitude: Series,
    /// Two beats of Jupiter with Saturn, and their sizes in radians.
    beats: [(f64, Angle); 2],
    /// The node of Jupiter's orbit, the plane of the orbit, and the tilt of Jupiter's
    /// equator against it.
    node: f64,
    orbit: DQuat,
    equator: DQuat,
}

impl E15 {
    // ANCHOR: parse
    /// Reads the waves of a moon, 0 for Io to 3 for Callisto. C++: `cd2com`.
    pub fn parse(text: &str, moon: usize) -> Result<Self, Mistake> {
        let mut table = Table::new(text);
        let corrections: [f64; 28] = table.numbers()?;
        let _: [f64; 22] = table.numbers()?;
        let constants: [f64; 28] = table.numbers()?;
        let _: [f64; 53] = table.numbers()?;
        let named: [f64; 99] = table.numbers()?;
        let _: [f64; 99] = table.numbers()?;
        let starts: [f64; 22] = table.numbers()?;
        let rates: [f64; 23] = table.numbers()?;
        let mean_distances: [f64; 4] = table.numbers()?;
        let mut waves = Vec::new();
        for sizes in SIZES {
            for size in sizes {
                let mut column = || {
                    (0..size)
                        .map(|_| table.number())
                        .collect::<Result<Vec<f64>, _>>()
                };
                waves.push([column()?, column()?, column()?]);
            }
        }
        let _smallest: f64 = table.number()?;
        let mut series = Vec::new();
        let counts = (0..waves.len())
            .map(|_| table.number())
            .collect::<Result<Vec<usize>, _>>()?;
        for ([sizes, starts_of_waves, rates_of_waves], count) in
            waves.into_iter().zip(counts)
        {
            let angles = starts_of_waves.into_iter().zip(rates_of_waves);
            let waves = sizes.into_iter().zip(angles).map(|(size, (start, rate))| {
                let code = [table.number()?, table.number()?];
                let mut angle = Angle { start, rate };
                let mut jupiter = 0.0;
                if parts(code).any(|part| multiple_of_jupiter(part).is_some()) {
                    angle.start = 0.0;
                    for part in parts(code) {
                        match multiple_of_jupiter(part) {
                            Some(multiple) => jupiter += multiple,
                            None => angle.start += named[part - 1],
                        }
                    }
                    angle.start += jupiter * starts[JUPITER];
                }
                Ok(Wave {
                    size,
                    angle,
                    jupiter,
                })
            });
            let mut waves = waves.collect::<Result<Vec<_>, Mistake>>()?;
            waves.truncate(count);
            series.push(Series(waves));
        }
        let mut series = series.into_iter().skip(3 * moon);
        let mut next = || series.next().unwrap_or(Series(Vec::new()));

        let angle = |k: usize| Angle {
            start: starts[k],
            rate: rates[k],
        };
        let constant = |k: usize| (constants[k] * (corrections[k] + 1.0)).to_radians();
        let beat = |size: f64, a: f64, b: f64, start: f64, rate: f64| {
            let mut beat = Angle::sum([(a, angle(SATURN)), (b, angle(JUPITER))]);
            beat.start += start.to_radians();
            beat.rate += rate.to_radians() / 365.25;
            (size.to_radians(), beat)
        };
        Ok(Self {
            mean_distance: mean_distances[moon],
            mean_longitude: angle(moon),
            origin: angle(ORIGIN),
            distance: next(),
            latitude: next(),
            longitude: next(),
            beats: [
                beat(0.034_39, 2.0, -1.0, 0.766_99, 0.0),
                beat(0.330_33, 5.0, -2.0, 64.262_88, -0.022_769_469_41),
            ],
            node: starts[NODE],
            orbit: turn(DVec3::Y * starts[NODE]) * turn(DVec3::X * constant(25)),
            equator: turn(DVec3::X * constant(24)),
        })
    }
    // ANCHOR_END: parse

    /// Reads the theory of a moon from an installation, if it is one of the four.
    pub fn read(
        installation: &Installation,
        moon: &str,
    ) -> Result<Option<Self>, FileError> {
        let Some(moon) = MOONS.iter().position(|&name| name == moon) else {
            return Ok(None);
        };
        let file = installation.read("Config/Jupiter/Data/ephem_e15.dat")?;
        Self::parse(&file.text, moon)
            .map(Some)
            .map_err(|mistake| file.wrong(mistake))
    }

    /// The number of oscillations.
    pub fn len(&self) -> usize {
        [&self.distance, &self.latitude, &self.longitude]
            .map(|series| series.0.len())
            .iter()
            .sum()
    }

    /// Whether there is nothing to add up.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Places in the lists of angles: where the moons begin to count, the mean anomalies of
/// Saturn and Jupiter, and the node of Jupiter's orbit.
const ORIGIN: usize = 14;
const SATURN: usize = 15;
const JUPITER: usize = 16;
const NODE: usize = 21;

/// The angles that a wave is made of. The file packs four numbers of two digits into one.
/// C++: `unkod`.
fn parts(code: [i64; 2]) -> impl Iterator<Item = usize> {
    code.into_iter()
        .flat_map(|code| [1_000_000, 10_000, 100, 1].map(|unit| -code / unit % 100))
        .filter_map(|part| usize::try_from(part).ok())
        .skip_while(|&part| part == 0)
        // The first two stand for the size of the wave.
        .skip(2)
        .filter(|&part| part > 0)
}

/// Seven parts are the mean anomaly of Jupiter, times -4 to 3 but not 0.
fn multiple_of_jupiter(part: usize) -> Option<f64> {
    [-4.0, -3.0, -2.0, -1.0, 1.0, 2.0, 3.0]
        .get(part.checked_sub(86)?)
        .copied()
}

// ANCHOR: state
impl Ephemeris for E15 {
    /// C++: `galsat`, `samjay`.
    fn state_at(&self, date: f64) -> StateVector {
        let t = date - EPOCH;
        let disturbance = self
            .beats
            .iter()
            .map(|(size, angle)| size * angle.at(t).sin())
            .sum();
        let [distance, distance_rate] = self.distance.at(t, disturbance);
        let [ahead, ahead_rate] = self.longitude.at(t, disturbance);
        // The latitude is given for a clock that runs with the longitude of the moon.
        let own_time = t + ahead.y / self.mean_longitude.rate;
        let own_rate = 1.0 + ahead_rate.y / self.mean_longitude.rate;
        let [above, above_rate] = self.latitude.at(own_time, disturbance);

        // A place in the plane of Jupiter's equator, or almost.
        let angle = Angle::sum([(1.0, self.mean_longitude), (-1.0, self.origin)]);
        let (sin, cos) = (angle.at(t) + ahead.y).sin_cos();
        let r = 1.0 + distance.x;
        let position = r * DVec3::new(cos, above.y, sin);
        let velocity = distance_rate.x / r * position
            + (angle.rate + ahead_rate.y) * r * DVec3::new(-sin, 0.0, cos)
            + r * above_rate.y * own_rate * DVec3::Y;

        // From there to the ecliptic. The origin of the longitudes moves, too.
        let to_orbit = turn(DVec3::Y * (self.origin.at(t) - self.node)) * self.equator;
        let position = to_orbit * position;
        let velocity = to_orbit * velocity
            + self.origin.rate * DVec3::new(-position.z, 0.0, position.x);
        let unit = self.mean_distance * ASTRONOMICAL_UNIT;
        self.orbit
            * StateVector {
                position: position * unit,
                velocity: velocity * unit / DAY,
            }
    }
}
// ANCHOR_END: state
