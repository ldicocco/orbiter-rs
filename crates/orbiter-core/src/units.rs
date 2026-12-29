//! Numbers for people: a distance in a few characters.
//!
//! Port of: Src/Orbiter/Astro.cpp
//! Not ported: `FloatStr`, `SciStr`, `AngleStr` (Volume 2, Chapter 10)

use std::fmt;

use crate::constants::ASTRONOMICAL_UNIT;

// ANCHOR: distance
/// A distance in meters, written with four digits and the letter of its unit: `6.371M` for
/// the radius of the Earth, `1.000AU` for the way to the Sun. C++: `DistStr`.
///
/// A precision, as in `{:.6}`, asks for another number of digits.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Distance(pub f64);

/// The distance from which the orbit of the Earth has a radius of one second of arc, in
/// meters. C++: `parsec`.
pub const PARSEC: f64 = 206_264.806_247_096_36 * ASTRONOMICAL_UNIT;

impl fmt::Display for Distance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (unit, letter) = match self.0.abs() {
            ..1e3 => (1.0, ""),
            ..1e6 => (1e3, "k"),
            ..1e9 => (1e6, "M"),
            ..1e12 => (1e9, "G"),
            // Below a thousand astronomical units.
            size if size < 1e3 * ASTRONOMICAL_UNIT => (ASTRONOMICAL_UNIT, "AU"),
            _ => (PARSEC, "pc"),
        };
        let number = self.0 / unit;
        let before_the_point = match number.abs() {
            // The original counts two digits for distances below ten meters.
            ..10.0 if unit == 1.0 => 2,
            ..10.0 => 1,
            ..100.0 => 2,
            ..1000.0 => 3,
            _ => 4,
        };
        let digits = f.precision().unwrap_or(4);
        let behind = digits.saturating_sub(before_the_point);
        write!(f, "{number:.behind$}{letter}")
    }
}
// ANCHOR_END: distance

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_distance_has_four_digits() {
        let text = |meters| Distance(meters).to_string();
        assert_eq!(text(6.5), "6.50");
        assert_eq!(text(65.0), "65.00");
        assert_eq!(text(650.0), "650.0");
        assert_eq!(text(-6500.0), "-6.500k");
        assert_eq!(text(6.371e6), "6.371M");
        assert_eq!(text(384.4e6), "384.4M");
        assert_eq!(text(149.6e9), "149.6G");
        assert_eq!(text(ASTRONOMICAL_UNIT * 30.07), "30.07AU");
        assert_eq!(text(1.3 * PARSEC), "1.300pc");
        assert_eq!(format!("{:.6}", Distance(6.371e6)), "6.37100M");
    }

    #[test]
    fn a_parsec_is_the_distance_of_a_second_of_arc() {
        let second = (1.0_f64 / 3600.0).to_radians();
        assert!((ASTRONOMICAL_UNIT / second.tan() / PARSEC - 1.0).abs() < 1e-10);
    }
}
