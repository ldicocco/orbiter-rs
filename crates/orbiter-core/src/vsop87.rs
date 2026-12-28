//! The planets, after the theory VSOP87 of P. Bretagnon and G. Francou (1988).
//!
//! Port of: Src/Celbody/Vsop87/Vsop87.cpp, Src/Celbody/Vsop87/Vsop87.h

use glam::{DVec2, DVec3, Vec3Swizzles};

use crate::config::Mistake;
use crate::constants::{ASTRONOMICAL_UNIT, DAY, MJD_J2000};
use crate::ephemeris::{Ephemeris, Point};
use crate::files::{FileError, Installation};
use crate::gravity::StateVector;
use crate::table::Table;

/// Days in a thousand Julian years, the unit of time of the theory.
const MILLENNIUM: f64 = 365_250.0;

// ANCHOR: series
/// A sum of oscillations for one coordinate. The oscillations in the group `k` are
/// multiplied by the time to the power `k`.
#[derive(Clone, Debug, PartialEq)]
struct Series(Vec<Vec<Term>>);

/// One oscillation, `size · cos(phase + rate · T)`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Term {
    size: f64,
    phase: f64,
    rate: f64,
}

impl Series {
    /// The sum and its rate of change, `t` thousands of years after J2000.
    fn at(&self, t: f64) -> DVec2 {
        let mut total = DVec2::ZERO;
        let (mut power, mut power_rate) = (1.0, 0.0);
        for (group, k) in self.0.iter().zip(1_u32..) {
            let sum: DVec2 = group.iter().map(|term| term.at(t)).sum();
            total += DVec2::new(sum.x * power, sum.y * power + sum.x * power_rate);
            power_rate = f64::from(k) * power;
            power *= t;
        }
        total
    }
}

impl Term {
    fn at(&self, t: f64) -> DVec2 {
        let (sin, cos) = (self.phase + self.rate * t).sin_cos();
        DVec2::new(self.size * cos, -self.size * self.rate * sin)
    }
}
// ANCHOR_END: series

// ANCHOR: accuracy
/// How exact a series has to be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Accuracy {
    /// The largest error, in radians for the angles, and as a part of the mean distance.
    pub limit: f64,
    /// The mean distance from the Sun, in astronomical units.
    pub mean_distance: f64,
}

impl Accuracy {
    /// How many terms of a group are needed. They are sorted by size.
    fn count(&self, group: &[Term], unit: f64, power: i32) -> usize {
        // Terms with a power of the time grow. The factor lets the limit hold for as long
        // as five thousand years; the original says "don't ask".
        let weight = 2.0 * 5_f64.powi(power) / unit;
        group
            .iter()
            .zip(1_u32..)
            .position(|(term, count)| {
                f64::from(count).sqrt() * term.size * weight < self.limit
            })
            .unwrap_or(group.len())
    }
}
// ANCHOR_END: accuracy

// ANCHOR: vsop
/// The path of a planet.
#[derive(Clone, Debug, PartialEq)]
pub struct Vsop87 {
    series: [Series; 3],
    variant: Variant,
    point: Point,
}

/// The versions of the theory that Orbiter uses. All have the ecliptic of J2000.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// Longitude, latitude and distance, seen from the Sun.
    B,
    /// Rectangular coordinates, seen from the barycenter of the solar system.
    E,
}
// ANCHOR_END: vsop

impl Vsop87 {
    // ANCHOR: parse
    /// Reads a series from its file and leaves out what is not needed. C++: `ReadData`.
    pub fn parse(
        text: &str,
        variant: Variant,
        accuracy: Accuracy,
    ) -> Result<Self, Mistake> {
        let mut table = Table::new(text);
        let highest: i32 = table.number()?;
        let mut coordinate = |unit| {
            let groups = (0..=highest).map(|power| {
                let count: usize = table.number()?;
                let mut group = (0..count)
                    .map(|_| {
                        let [size, phase, rate] = table.numbers()?;
                        Ok(Term { size, phase, rate })
                    })
                    .collect::<Result<Vec<_>, Mistake>>()?;
                group.truncate(accuracy.count(&group, unit, power));
                Ok(group)
            });
            groups.collect::<Result<_, Mistake>>().map(Series)
        };
        Ok(Self {
            series: [
                coordinate(1.0)?,
                coordinate(1.0)?,
                coordinate(accuracy.mean_distance)?,
            ],
            variant,
            point: Point::Center,
        })
    }
    // ANCHOR_END: parse

    /// The number of oscillations.
    pub fn len(&self) -> usize {
        self.series
            .iter()
            .flat_map(|series| &series.0)
            .map(Vec::len)
            .sum()
    }

    /// Whether there is nothing to add up.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    // ANCHOR: planets
    /// Reads the theory of the Sun or a planet from an installation, if there is one.
    /// `limit` is the `ErrorLimit` of its file.
    pub fn read(
        installation: &Installation,
        planet: &str,
        limit: Option<f64>,
    ) -> Result<Option<Self>, FileError> {
        use Point::{Barycenter, Center};
        // The mean distances, from the constructors of the original's modules, only decide
        // how many terms are used. For the Earth the authors have separated the planet from
        // its moon; from Mars on, the theory describes the barycenter.
        let (mean_distance, point) = match planet {
            "Sun" => (1.0, Center),
            "Mercury" => (0.39, Center),
            "Venus" => (0.72, Center),
            "Earth" => (1.0, Center),
            "Mars" => (1.5, Barycenter),
            "Jupiter" => (5.2, Barycenter),
            "Saturn" => (9.6, Barycenter),
            "Uranus" => (19.2, Barycenter),
            "Neptune" => (30.1, Barycenter),
            _ => return Ok(None),
        };
        let variant = if planet == "Sun" {
            Variant::E
        } else {
            Variant::B
        };
        let accuracy = Accuracy {
            limit: limit.unwrap_or(1e-6),
            mean_distance,
        };
        let file = installation
            .read(&format!("Config/{planet}/Data/Vsop87{variant:?}.dat"))?;
        let theory = Self::parse(&file.text, variant, accuracy)
            .map_err(|mistake| file.wrong(mistake))?;
        Ok(Some(Self { point, ..theory }))
    }
    // ANCHOR_END: planets
}

// ANCHOR: state
impl Ephemeris for Vsop87 {
    /// C++: `VsopEphem`.
    fn state_at(&self, date: f64) -> StateVector {
        let t = (date - MJD_J2000) / MILLENNIUM;
        let [a, b, c] = self.series.each_ref().map(|series| series.at(t));
        let values = DVec3::new(a.x, b.x, c.x);
        let rates = DVec3::new(a.y, b.y, c.y) / (MILLENNIUM * DAY);
        let state = match self.variant {
            Variant::B => StateVector::from_polar(values, rates),
            Variant::E => StateVector {
                position: values.xzy(),
                velocity: rates.xzy(),
            },
        };
        StateVector {
            position: state.position * ASTRONOMICAL_UNIT,
            velocity: state.velocity * ASTRONOMICAL_UNIT,
        }
    }

    fn point(&self) -> Point {
        self.point
    }
}
// ANCHOR_END: state

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_near, cases, number, numbers, section};

    use super::*;

    #[test]
    fn an_invented_series_is_read_and_summed_like_the_original() {
        let golden = section("planets", "invented");
        let text = golden["file"].as_str().expect("a text");
        for case in cases(&golden["cases"]) {
            let accuracy = Accuracy {
                limit: number(&case["limit"]),
                mean_distance: number(&golden["mean_distance"]),
            };
            let theory = Vsop87::parse(text, Variant::B, accuracy).expect("a series");
            assert_eq!(theory.len() as f64, number(&case["terms"]));
            for (date, state) in cases(&case["mjd"]).iter().zip(cases(&case["state"])) {
                let ours = theory.state_at(number(date));
                let [x, y, z, vx, vy, vz] = numbers(state);
                assert_near(ours.position, [x, y, z], 1e-12);
                assert_near(ours.velocity, [vx, vy, vz], 1e-12);
            }
        }
    }

    #[test]
    fn a_file_that_ends_too_early_is_a_mistake() {
        let accuracy = Accuracy {
            limit: 1e-6,
            mean_distance: 1.0,
        };
        let mistake =
            Vsop87::parse("0\n2\n1.0 0.0 0.0\n", Variant::B, accuracy).unwrap_err();
        assert_eq!((mistake.line, mistake.text.as_str()), (3, ""));
    }
}
