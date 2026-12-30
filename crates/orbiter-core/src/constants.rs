//! Physical and astronomical constants, with the values that Orbiter uses.
//!
//! Port of: Src/Orbiter/Astro.h, Orbitersdk/include/OrbiterAPI.h
//! Not ported: the functions of `Astro.h`, which are in `dates.rs` and `frames.rs`
//!
//! Some values are older than today's best ones. They stay, because Orbiter's
//! trajectories, and the scenarios made with them, depend on them.

// ANCHOR: constants
/// Newton's gravitational constant, in m³ kg⁻¹ s⁻². C++: `Ggrav`.
///
/// The CODATA value of 1986. Newer ones differ in the fourth digit (6.674 30e-11), but
/// only the product with a mass matters, and Orbiter's masses are chosen to fit.
pub const GRAVITATIONAL_CONSTANT: f64 = 6.672_59e-11;

/// The speed of light, in m/s. C++: `C0`.
pub const SPEED_OF_LIGHT: f64 = 299_792_458.0;

/// The time light takes for one astronomical unit, in seconds. C++: `TAUA`.
pub const LIGHT_TIME_AU: f64 = 499.004_783_806;

/// The astronomical unit, in meters. C++: `AU`.
pub const ASTRONOMICAL_UNIT: f64 = SPEED_OF_LIGHT * LIGHT_TIME_AU;

/// The epoch J2000, noon on 1 January 2000, as a Modified Julian Date. C++: `MJD2000`.
pub const MJD_J2000: f64 = 51_544.5;

/// The seconds of a day.
pub const DAY: f64 = 86_400.0;
// ANCHOR_END: constants

/// The pressure of the air at sea level on Earth, in pascals. C++: `ATMP`.
pub const SEA_LEVEL_PRESSURE: f64 = 101.4e3;

/// The gravity that engineers use to turn an exhaust speed into seconds, in m/s².
pub const STANDARD_GRAVITY: f64 = 9.806_65;

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_close, number, section};

    use super::*;

    #[test]
    fn the_constants_are_the_originals() {
        let golden = section("math", "constants");
        for (name, value) in [
            ("gravitational_constant", GRAVITATIONAL_CONSTANT),
            ("speed_of_light", SPEED_OF_LIGHT),
            ("light_time_au", LIGHT_TIME_AU),
            ("astronomical_unit", ASTRONOMICAL_UNIT),
            ("mjd_j2000", MJD_J2000),
        ] {
            assert_close(value, number(&golden[name]), 0.0);
        }
    }
}
