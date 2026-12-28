//! The gravity of a body that is not a ball: the bulge, and all the lumps after it.
//!
//! Port of: Src/Orbiter/PinesGrav.cpp, Src/Orbiter/Psys.cpp, Src/Orbiter/Celbody.cpp
//!
//! `PinesGrav.cpp` is copyright (c) Matthew Hume, under the MIT License. It follows
//! S. Pines, "Uniform Representation of the Gravitational Potential and its Derivatives",
//! AIAA Journal 11 (1973), and R. Eckman, A. Brown and D. Adamo, "Normalization and
//! Implementation of Three Gravitational Acceleration Models", NASA.

use std::iter::successors;

use glam::{DVec2, DVec3};

use crate::config::Mistake;
use crate::files::{FileError, Installation};
use crate::system::CelestialBody;
use crate::table::Table;

// ANCHOR: harmonics
/// What a body's field of gravity has besides that of a ball, as a sum of waves around the
/// globe.
#[derive(Clone, Debug, PartialEq)]
pub struct Harmonics {
    /// The radius to which the coefficients refer, in meters. It need not be the radius of
    /// the body.
    pub radius: f64,
    /// The gravitational parameter to which they refer, in m³/s².
    pub mu: f64,
    /// The highest degree.
    pub degree: usize,
    /// All waves, row by row: one of degree 0, two of degree 1, three of degree 2 ...
    waves: Vec<Wave>,
}

/// A wave: its strength, and what depends on nothing but its degree and order.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Wave {
    /// The coefficients C and S, normalized.
    strength: DVec2,
    /// The two factors that lead to this wave from the same order in the last two rows.
    from: [f64; 2],
    /// The factor for the slope toward the next order.
    slope: f64,
}
// ANCHOR_END: harmonics

/// The place of a wave in the list.
const fn index(degree: usize, order: usize) -> usize {
    degree * (degree + 1) / 2 + order
}

impl Harmonics {
    // ANCHOR: new
    /// A field without any wave, up to a degree.
    fn new(radius: f64, mu: f64, degree: usize) -> Self {
        let wave = |n: usize, m: usize| {
            let [low, high] = [n - m, n + m].map(|number| number as f64);
            let n = n as f64;
            let twice = (2.0 * n - 1.0) * (2.0 * n + 1.0);
            let from = if low == 0.0 {
                // The first wave of an order comes from the row above, one to the left.
                [0.0; 2]
            } else {
                let past = (2.0 * n + 1.0) * (low - 1.0) * (high - 1.0);
                [
                    (twice / (low * high)).sqrt(),
                    (past / ((2.0 * n - 3.0) * low * high)).max(0.0).sqrt(),
                ]
            };
            let slope = low * (high + 1.0) * if m == 0 { 0.5 } else { 1.0 };
            Wave {
                strength: DVec2::ZERO,
                from,
                slope: slope.sqrt(),
            }
        };
        let rows = (0..=degree).flat_map(|n| (0..=n).map(move |m| (n, m)));
        Self {
            radius,
            mu,
            degree,
            waves: rows.map(|(n, m)| wave(n, m)).collect(),
        }
    }
    // ANCHOR_END: new

    // ANCHOR: zonal
    /// A field of rings around the axis, from the numbers J₂, J₃, J₄ ... C++: `JCoeff`.
    // DIVERGES: the original stops after J₄, and at the first number that is very small.
    pub fn zonal(radius: f64, mu: f64, numbers: &[f64]) -> Self {
        let mut field = Self::new(radius, mu, numbers.len() + 1);
        for (degree, number) in (2..).zip(numbers) {
            let normal = (2.0 * degree as f64 + 1.0).sqrt();
            field.waves[index(degree, 0)].strength.x = -number / normal;
        }
        field
    }
    // ANCHOR_END: zonal

    // ANCHOR: parse
    /// Reads a file in the format SHADR of NASA's Planetary Data System, up to a degree.
    /// C++: `PinesGravProp::readGravModel`.
    pub fn parse(text: &str, degree: usize) -> Result<Self, Mistake> {
        let mut table = Table::new(text);
        let [radius, mu, _error] = table.numbers()?;
        let complete: usize = table.number()?;
        let [_order, _normalized, _latitude, _longitude] = table.numbers()?;
        // The file has kilometers.
        let mut field = Self::new(radius * 1e3, mu * 1e9, degree.min(complete));
        // There is no line for degree 0, which is the ball.
        for _ in 1..field.waves.len() {
            let [n, m] = [table.number()?, table.number()?];
            let [c, s, _error_of_c, _error_of_s] = table.numbers()?;
            if let Some(wave) = field.waves.get_mut(index(n, m)) {
                wave.strength = DVec2::new(c, s);
            }
        }
        Ok(field)
    }

    /// Reads the field that the file of a body asks for. `None` means that it is a ball.
    // DIVERGES: without the file, the original writes a line into its log and goes on with
    // `JCoeff` or a ball. Here it is an error, and the caller decides.
    pub fn read(
        installation: &Installation,
        body: &CelestialBody,
    ) -> Result<Option<Self>, FileError> {
        let shape = &body.shape;
        if let Some((name, degree)) = &shape.field {
            let file = installation.read(&format!("GravityModels/{name}"))?;
            return Self::parse(&file.text, *degree as usize)
                .map(Some)
                .map_err(|mistake| file.wrong(mistake));
        }
        let mu = crate::constants::GRAVITATIONAL_CONSTANT * body.mass;
        let zonal = (!shape.zonal.is_empty())
            .then(|| Self::zonal(body.radius, mu, &shape.zonal));
        Ok(zonal)
    }
    // ANCHOR_END: parse

    // ANCHOR: sum
    /// The potential in J/kg and the acceleration, in the axes of the body.
    /// C++: `PinesGravProp::GetPinesGrav`.
    pub fn sum(&self, position: DVec3) -> (f64, DVec3) {
        let degree = self.degree;
        let distance = position.length();
        // Pines's axes are right-handed, with z to the north.
        let [s, t, u] = [position.x, position.z, position.y].map(|x| x / distance);
        // The powers of s + it. They are cos(mλ) and sin(mλ), times cos(φ) to the power m.
        let around: Vec<_> =
            successors(Some(DVec2::X), |power| Some(power.rotate(DVec2::new(s, t))))
                .take(degree + 1)
                .collect();
        // The last three rows of Legendre's functions, without those powers of cos(φ).
        let [mut row, mut last, mut older] = [(); 3].map(|()| vec![0.0; degree + 2]);

        let shrink = self.radius / distance;
        let mut scale = self.mu / distance;
        let mut waves = self.waves.iter();
        let mut potential = 0.0;
        let mut level = DVec2::ZERO;
        let [mut north, mut outward] = [0.0; 2];
        for n in 0..=degree {
            for (m, wave) in waves.as_slice()[..=n].iter().enumerate() {
                row[m] = wave.from[0] * u * last[m] - wave.from[1] * older[m];
            }
            row[n] = match n {
                0 => 1.0,
                1 => 3.0_f64.sqrt(),
                _ => last[n - 1] * (1.0 + 0.5 / n as f64).sqrt(),
            };
            for (m, wave) in waves.by_ref().take(n + 1).enumerate() {
                let here = scale * wave.strength.dot(around[m]);
                let slope = wave.slope * row[m + 1];
                potential -= here * row[m];
                north += here * slope;
                outward += here * ((n + m + 1) as f64 * row[m] + u * slope);
                if m > 0 {
                    let before = around[m - 1];
                    level += DVec2::new(
                        before.dot(wave.strength),
                        before.perp_dot(wave.strength),
                    ) * (scale * m as f64 * row[m]);
                }
            }
            scale *= shrink;
            (row, last, older) = (older, row, last);
        }
        let up = DVec3::new(s, u, t);
        let acceleration = DVec3::new(level.x, north, level.y) - up * outward;
        (potential, acceleration / distance)
    }
    // ANCHOR_END: sum
}

#[cfg(test)]
mod tests {
    use glam::{DMat3, Vec3Swizzles};
    use orbiter_golden::{
        assert_close, assert_near, cases, gravity_file, number, numbers, section,
    };

    use super::*;

    // ANCHOR: test_pines
    #[test]
    fn the_earth_and_the_moon_pull_as_in_the_original() {
        for (number, case) in cases(&section("dynamics", "pines")).iter().enumerate() {
            let field = Harmonics::parse(&gravity_file(number), 10).expect("a file");
            assert_eq!(field.degree, 10);
            for sample in cases(&case["samples"]) {
                // The original's function has kilometers and right-handed axes.
                let ours = |key: &str| DVec3::from(numbers(&sample[key])).xzy() * 1e3;
                let (_, pull) = field.sum(ours("p"));
                assert_near(pull, ours("g").into(), 1e-13);
            }
        }
    }
    // ANCHOR_END: test_pines

    #[test]
    fn rings_pull_as_in_the_original() {
        for case in cases(&section("dynamics", "gaccpert")) {
            if case["use_pines"] == true {
                continue;
            }
            let zonal: Vec<_> = cases(&case["jcoeff"]).iter().map(number).collect();
            let mu = crate::constants::GRAVITATIONAL_CONSTANT * number(&case["mass"]);
            let field = Harmonics::zonal(number(&case["size"]), mu, &zonal);
            // The original's matrix is written row by row.
            let axes = DMat3::from_cols_array(&numbers(&case["grot"])).transpose();
            for sample in cases(&case["samples"]) {
                let ship = axes.transpose() * -DVec3::from(numbers(&sample["rpos"]));
                let (_, pull) = field.sum(ship);
                assert_near(axes * pull, numbers(&sample["dg"]), 1e-12);
            }
        }
    }

    // ANCHOR: test_slope
    #[test]
    fn the_pull_is_the_slope_of_the_potential() {
        let field = Harmonics::parse(&gravity_file(0), 10).expect("a file");
        // One of the places is the pole, where longitude has no meaning.
        for place in [
            DVec3::new(4.0e6, 3.0e6, -4.2e6),
            DVec3::new(0.0, 6.6e6, 0.0),
            DVec3::new(-1.0, -6.6e6, 0.5),
        ] {
            let (_, pull) = field.sum(place);
            let slope = DVec3::AXES.map(|axis| {
                let [front, back] =
                    [1.0, -1.0].map(|side| field.sum(place + axis * side * 1e3).0);
                (back - front) / 2e3
            });
            assert_near(pull, slope, 1e-6);
        }
    }
    // ANCHOR_END: test_slope

    #[test]
    fn the_bulge_is_what_books_say() {
        let j2 = 1.0826e-3;
        let field = Harmonics::zonal(6.378e6, 3.986e14, &[j2]);
        let place = DVec3::new(7e6, 0.0, 0.0);
        let (potential, pull) = field.sum(place);
        let size = j2 * (6.378_f64 / 7.0).powi(2) * 3.986e14 / 7e6;
        assert_close(potential, -size / 2.0, 1e-14);
        assert_near(pull, [-1.5 * size / 7e6, 0.0, 0.0], 1e-14);
    }
}
