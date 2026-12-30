//! The Moon, after the theory ELP2000-82 of M. Chapront-Touzé and J. Chapront (1983).
//!
//! Port of: Src/Celbody/Moon/ELP82.cpp, Src/Celbody/Moon/Moon.cpp
//! Not ported: the terms for the tides, relativity and the pulls of the planets; the
//!   original has the first two switched off and never had the third

use std::array;
use std::f64::consts::{FRAC_PI_2, PI};

use glam::{DQuat, DVec2, DVec3};

use crate::config::Mistake;
use crate::constants::{DAY, MJD_J2000};
use crate::ephemeris::Ephemeris;
use crate::files::{FileError, Installation};
use crate::gravity::StateVector;
use crate::table::Table;

/// Days in a Julian century, the unit of time of the theory.
const CENTURY: f64 = 36_525.0;
/// An arcsecond in radians.
const ARCSECOND: f64 = PI / 648_000.0;

/// An angle that grows with the time: the coefficients of a polynomial.
type Angle = [f64; 5];

/// An angle in degrees, minutes and seconds, and its changes in arcseconds.
const fn angle(degrees: [f64; 3], rates: [f64; 4]) -> Angle {
    let [d, m, s] = degrees;
    let [a, b, c, e] = rates;
    [
        (d * 3600.0 + m * 60.0 + s) * ARCSECOND,
        a * ARCSECOND,
        b * ARCSECOND,
        c * ARCSECOND,
        e * ARCSECOND,
    ]
}

// ANCHOR: angles
/// The mean longitude of the Moon.
const MOON: Angle = angle(
    [218.0, 18.0, 59.955_71],
    [1_732_559_343.736_04, -5.8883, 0.6604e-2, -0.3169e-4],
);
/// The longitude of the Moon's perigee.
const PERIGEE: Angle = angle(
    [83.0, 21.0, 11.674_75],
    [14_643_420.263_2, -38.2776, -0.450_47e-1, 0.213_01e-3],
);
/// The longitude of the ascending node.
const NODE: Angle = angle(
    [125.0, 2.0, 40.398_16],
    [-6_967_919.362_2, 6.3622, 0.7625e-2, -0.3586e-4],
);
/// The mean longitude of the Earth, or rather of its barycenter with the Moon.
const EARTH: Angle = angle(
    [100.0, 27.0, 59.220_59],
    [129_597_742.275_8, -0.0202, 0.9e-5, 0.15e-6],
);
/// The longitude of the Earth's perihelion.
const PERIHELION: Angle = angle(
    [102.0, 56.0, 14.427_53],
    [1161.2283, 0.5327, -0.138e-3, 0.0],
);

/// The four angles on which everything depends, after C.-E. Delaunay (1860).
fn delaunay() -> [Angle; 4] {
    let difference = |a: Angle, b: Angle| array::from_fn(|k| a[k] - b[k]);
    let mut elongation = difference(MOON, EARTH);
    elongation[0] += PI;
    [
        // How far the Moon is ahead of the Sun.
        elongation,
        // Mean anomaly of the Sun, and of the Moon.
        difference(EARTH, PERIHELION),
        difference(MOON, PERIGEE),
        // How far the Moon is from its node.
        difference(MOON, NODE),
    ]
}
// ANCHOR_END: angles

// ANCHOR: wave
/// One oscillation, `size · sin(angle)`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Wave {
    size: f64,
    angle: Angle,
}

/// The value and the rate of change of a polynomial.
fn polynomial(coefficients: &[f64], t: f64) -> DVec2 {
    coefficients.iter().rev().fold(DVec2::ZERO, |sum, &next| {
        DVec2::new(sum.x * t + next, sum.y * t + sum.x)
    })
}

impl Wave {
    fn at(&self, t: f64) -> DVec2 {
        let angle = polynomial(&self.angle, t);
        let (sin, cos) = angle.x.sin_cos();
        self.size * DVec2::new(sin, cos * angle.y)
    }
}
// ANCHOR_END: wave

/// The path of the Moon around the Earth.
#[derive(Clone, Debug, PartialEq)]
pub struct Elp82 {
    /// Longitude and latitude in arcseconds, and distance in kilometers.
    waves: [Vec<Wave>; 3],
}

/// The mean distance in the theory, and the one that fits the observations, in kilometers.
const THEORY_DISTANCE: f64 = 384_747.980_674_316_5;
const DISTANCE: f64 = 384_747.980_644_895_4;

impl Elp82 {
    // ANCHOR: parse
    /// Reads the terms of the main problem, the Moon with the Earth and the Sun, that are
    /// larger than `limit`, in radians or as a part of the distance. C++: `ELP82_read`.
    pub fn parse(text: &str, limit: f64) -> Result<Self, Mistake> {
        let mut table = Table::new(text);
        let arguments = delaunay();
        let mut waves = |unit: f64, is_distance: bool| {
            let count: usize = table.number()?;
            let mut waves = Vec::new();
            for _ in 0..count {
                let multiples: [f64; 4] = table.numbers()?;
                let coefficients: [f64; 7] = table.numbers()?;
                if coefficients[0].abs() < limit * unit {
                    continue;
                }
                let mut angle = array::from_fn(|k| {
                    multiples
                        .iter()
                        .zip(&arguments)
                        .map(|(n, argument)| n * argument[k])
                        .sum()
                });
                if is_distance {
                    // A cosine is a sine that is a quarter turn ahead.
                    angle[0] += FRAC_PI_2;
                }
                waves.push(Wave {
                    size: corrected(coefficients, is_distance),
                    angle,
                });
            }
            Ok(waves)
        };
        Ok(Self {
            waves: [
                waves(1.0 / ARCSECOND, false)?,
                waves(1.0 / ARCSECOND, false)?,
                waves(THEORY_DISTANCE, true)?,
            ],
        })
    }
    // ANCHOR_END: parse

    /// Reads the theory from an installation. `limit` is the `ErrorLimit` of the file.
    pub fn read(
        installation: &Installation,
        limit: Option<f64>,
    ) -> Result<Self, FileError> {
        let file = installation.read("Config/Moon/Data/ELP82.dat")?;
        Self::parse(&file.text, limit.unwrap_or(1e-6))
            .map_err(|mistake| file.wrong(mistake))
    }

    /// The number of oscillations.
    pub fn len(&self) -> usize {
        self.waves.iter().map(Vec::len).sum()
    }

    /// Whether there is nothing to add up.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// The size of a term, with small corrections of the constants of the theory that make it
/// fit the ephemeris DE200.
fn corrected(coefficients: [f64; 7], is_distance: bool) -> f64 {
    const MONTHS: f64 = 0.074_801_329_518;
    const DISTANCES: f64 = 0.002_571_881_335;
    const MOON_RATE: f64 = 0.556_04 * ARCSECOND / MOON[1];
    const EARTH_RATE: f64 = -0.064_24 * ARCSECOND / MOON[1];
    const INCLINATION: f64 = -0.080_66 * ARCSECOND;
    const ECCENTRICITY: f64 = 0.017_89 * ARCSECOND;
    const EARTH_ECCENTRICITY: f64 = -0.128_79 * ARCSECOND;

    let [mut size, m, inclination, e, earth_e, distances, _] = coefficients;
    let months = m + 2.0 * DISTANCES / (3.0 * MONTHS) * distances;
    if is_distance {
        size -= 2.0 / 3.0 * size * MOON_RATE;
    }
    size + months * (EARTH_RATE - MONTHS * MOON_RATE)
        + inclination * INCLINATION
        + e * ECCENTRICITY
        + earth_e * EARTH_ECCENTRICITY
}

// ANCHOR: state
impl Ephemeris for Elp82 {
    /// C++: `ELP82`.
    fn state_at(&self, date: f64) -> StateVector {
        let t = (date - MJD_J2000) / CENTURY;
        let [longitude, latitude, distance] = self
            .waves
            .each_ref()
            .map(|waves| waves.iter().map(|wave| wave.at(t)).sum::<DVec2>());
        let l = polynomial(&MOON, t) + longitude * ARCSECOND;
        let b = latitude * ARCSECOND;
        let r = distance * (DISTANCE / THEORY_DISTANCE) * 1e3;
        let state = StateVector::from_polar(
            DVec3::new(l.x, b.x, r.x),
            DVec3::new(l.y, b.y, r.y) / (CENTURY * DAY),
        );
        // DIVERGES: in the original, the part of the velocity that comes from the turn
        // of the ecliptic has a mistake. It grows by some 50 micrometers per second in
        // a century.
        let (turn, spin) = turn_of_the_ecliptic(t);
        let position = turn * state.position;
        StateVector {
            position,
            velocity: turn * state.velocity + spin.cross(position) / (CENTURY * DAY),
        }
    }
}
// ANCHOR_END: state

/// The turn from the ecliptic at the time `t` to that of J2000, and its angular velocity in
/// radians per century, after J. Laskar (1986).
fn turn_of_the_ecliptic(t: f64) -> (DQuat, DVec3) {
    // The sine of half the inclination, times the sine and the cosine of the node.
    const P: [f64; 6] = [
        0.0,
        0.101_803_91e-4,
        0.470_204_39e-6,
        -0.541_736_7e-9,
        -0.250_794_8e-11,
        0.463_486e-14,
    ];
    const Q: [f64; 6] = [
        0.0,
        -0.113_469_002e-3,
        0.123_726_74e-6,
        0.126_541_7e-8,
        -0.137_180_8e-11,
        -0.320_334e-14,
    ];
    let p = polynomial(&P, t);
    let q = polynomial(&Q, t);
    let w = (1.0 - p.x * p.x - q.x * q.x).sqrt();
    let turn = DQuat::from_xyzw(-q.x, 0.0, -p.x, w);
    let change = DQuat::from_xyzw(-q.y, 0.0, -p.y, -(p.x * p.y + q.x * q.y) / w);
    (turn, 2.0 * (change * turn.conjugate()).xyz())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polynomials_know_their_rate() {
        assert_eq!(polynomial(&[1.0, 2.0, 3.0], 2.0), DVec2::new(17.0, 14.0));
    }

    #[test]
    fn the_turn_of_the_ecliptic_knows_its_rate() {
        const STEP: f64 = 1e-3;
        let at = |t| turn_of_the_ecliptic(t).0 * DVec3::new(1.0, 2.0, 3.0);
        let measured = (at(5.0 + STEP) - at(5.0 - STEP)) / (2.0 * STEP);
        let (turn, spin) = turn_of_the_ecliptic(5.0);
        assert!((turn.length() - 1.0).abs() < 1e-15);
        assert!(measured.abs_diff_eq(spin.cross(at(5.0)), 1e-11));
    }
}
