//! Numbers for people: a distance or a speed in a few characters.
//!
//! Port of: Src/Orbiter/Astro.cpp
//! Not ported: `SciStr`, `AngleStr`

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
            // Below a thousand astronomical units.
            size if size < 1e12 => prefix(size),
            size if size < 1e3 * ASTRONOMICAL_UNIT => (ASTRONOMICAL_UNIT, "AU"),
            _ => (PARSEC, "pc"),
        };
        let digits = f.precision().unwrap_or(4);
        write_digits(f, self.0 / unit, digits, unit == 1.0)?;
        f.write_str(letter)
    }
}

/// The unit of a number below 10¹², and its letter.
fn prefix(size: f64) -> (f64, &'static str) {
    match size {
        ..1e3 => (1.0, ""),
        ..1e6 => (1e3, "k"),
        ..1e9 => (1e6, "M"),
        _ => (1e9, "G"),
    }
}

/// So many digits, before and behind the point together.
fn write_digits(
    f: &mut fmt::Formatter<'_>,
    number: f64,
    digits: usize,
    is_plain: bool,
) -> fmt::Result {
    let before_the_point = match number.abs() {
        // The original counts two digits for numbers below ten without a letter.
        ..10.0 if is_plain => 2,
        ..10.0 => 1,
        ..100.0 => 2,
        ..1000.0 => 3,
        _ => 4,
    };
    // Somebody who asks for less than that gets six, as in C.
    let behind = digits.checked_sub(before_the_point).unwrap_or(6);
    write!(f, "{number:.behind$}")
}
// ANCHOR_END: distance

// ANCHOR: reading
/// Any other number on an instrument, such as a speed or a time in seconds, in the same
/// way: `7.673k`, `95.00`. C++: `FloatStr`, `FormatValue`.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Reading(pub f64);

impl fmt::Display for Reading {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (unit, letter) = match self.0.abs() {
            size if size < 1e12 => prefix(size),
            size if size < 1e15 => (1e12, "T"),
            // As C writes it: with the sign of the exponent.
            _ => return f.write_str(&format!("{:.0e}", self.0).replace('e', "e+")),
        };
        let digits = f.precision().unwrap_or(4);
        write_digits(f, self.0 / unit, digits, unit == 1.0)?;
        f.write_str(letter)
    }
}

/// A number with room for its sign: a column of them does not jump when one of them becomes
/// negative.
pub fn signed(number: impl fmt::Display) -> String {
    let text = number.to_string();
    if text.starts_with('-') {
        text
    } else {
        format!(" {text}")
    }
}
// ANCHOR_END: reading

/// The number of an instrument with its unit, as a text has it: `370.0 km`, and not
/// `370.0k`. If the number brings a whole unit along, as in `1.524 AU`, it stays.
pub fn measured(number: impl fmt::Display, unit: &str) -> String {
    let text = number.to_string();
    let digits = text.trim_end_matches(char::is_alphabetic);
    match &text[digits.len()..] {
        own @ ("AU" | "pc") => format!("{digits} {own}"),
        letter => format!("{digits} {letter}{unit}"),
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::PI;

    use super::*;

    #[test]
    fn a_unit_stands_behind_its_number() {
        assert_eq!(measured(Distance(370e3), "m"), "370.0 km");
        assert_eq!(measured(Distance(-2.5), "m"), "-2.50 m");
        assert_eq!(measured(Distance(1.43e12), "m"), "9.559 AU");
        assert_eq!(measured(Reading(7.395e3), "m/s"), "7.395 km/s");
        assert_eq!(measured(Reading(2e17), "N"), "2e+17 N");
    }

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
    fn a_column_of_numbers_does_not_jump() {
        let text = |number| signed(Reading(number));
        assert_eq!(text(7672.6), " 7.673k");
        assert_eq!(text(-95.0), "-95.00");
        assert_eq!(text(5.5e12), " 5.500T");
        assert_eq!(text(2e17), " 2e+17");
        assert_eq!(text(-3.1e15), "-3e+15");
        assert_eq!(format!("{:.0}", Reading(PI)), "3.141593");
        assert_eq!(format!("{:.2}", Reading(PI)), "3");
    }

    #[test]
    fn a_parsec_is_the_distance_of_a_second_of_arc() {
        let second = (1.0_f64 / 3600.0).to_radians();
        assert!((ASTRONOMICAL_UNIT / second.tan() / PARSEC - 1.0).abs() < 1e-10);
    }
}
