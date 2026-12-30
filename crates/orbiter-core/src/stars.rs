//! The stars of the night: where they are, how bright and in which color.
//!
//! Port of: Src/Orbiter/CelSphereAPI.cpp
//! Not ported: the linear way to choose the brightness; the constellations, which are in
//!   `constellations.rs`

use glam::DVec3;

use crate::frames::Place;

// ANCHOR: star
/// A star, as seen from the solar system.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Star {
    /// The direction in the frame of the ecliptic.
    pub direction: DVec3,
    /// The apparent magnitude: the brighter the star, the smaller the number.
    pub magnitude: f64,
    /// The class of its spectrum as a number. Blue stars have small ones and red stars
    /// large ones.
    pub spectrum: u16,
}

impl Star {
    /// Reads the original's star catalogue, `star.bin`, in which the brightest stars come
    /// first. C++: `CelestialSphere::LoadStarData`.
    pub fn read(bytes: &[u8]) -> Vec<Self> {
        let (records, _) = bytes.as_chunks::<14>();
        records.iter().map(Self::from).collect()
    }
}

/// Three numbers as `f32` and one with two bytes.
impl From<&[u8; 14]> for Star {
    fn from(record: &[u8; 14]) -> Self {
        let [a, b, c, d, e, f, g, h, i, j, k, l, m, n] = *record;
        let number = |bytes| f64::from(f32::from_le_bytes(bytes));
        let place = Place {
            longitude: number([a, b, c, d]),
            latitude: number([e, f, g, h]),
            radius: 1.0,
        };
        Self {
            direction: place.into(),
            magnitude: number([i, j, k, l]),
            spectrum: u16::from_le_bytes([m, n]),
        }
    }
}
// ANCHOR_END: star

// ANCHOR: light
/// How many times more light comes from a star than from one with magnitude 0.
pub fn light(magnitude: f64) -> f64 {
    100_f64.powf(-magnitude / 5.0)
}
// ANCHOR_END: light

// ANCHOR: brightness
/// How bright stars are drawn. C++: `StarRenderPrm`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StarBrightness {
    /// Stars up to this magnitude are as bright as possible.
    pub brightest: f64,
    /// Stars from this magnitude on are not drawn.
    pub faintest: f64,
    /// How bright the faintest of them is.
    pub smallest: f64,
}

impl Default for StarBrightness {
    fn default() -> Self {
        Self {
            brightest: 2.0,
            faintest: 8.0,
            smallest: 0.1,
        }
    }
}

impl StarBrightness {
    /// The red, green and blue light of a star on the screen, each from 0 to 1.
    /// C++: `CelestialSphere::StarData2RenderData`.
    pub fn color(&self, star: &Star) -> [f64; 3] {
        let slope = -self.smallest.ln() / (self.faintest - self.brightest);
        let brightness = (-(star.magnitude - self.brightest) * slope).exp();
        let brightness = brightness.max(self.smallest).min(1.0);

        let spectrum = f64::from(star.spectrum);
        // From `low` to `high` while the spectrum goes from `from` to `to`.
        let between = |[from, to]: [f64; 2], [low, high]: [f64; 2]| {
            low + (spectrum - from) / (to - from) * (high - low)
        };
        let red = between([0.0, 25.0], [0.75, 1.0]).min(1.0);
        let green = between([0.0, 20.0], [0.85, 1.0])
            .min(between([50.0, 70.0], [1.0, 0.75]))
            .min(1.0);
        let blue = between([30.0, 70.0], [1.0, 0.6]).min(1.0);

        // A colored star has as much light as a white one, unless a color would exceed 1.
        let largest = red.max(green).max(blue);
        let scale = (3.0 / (red + green + blue)).min(1.0 / (brightness * largest));
        [red, green, blue].map(|part| (brightness * scale * part).min(1.0))
    }
}
// ANCHOR_END: brightness

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_close, assert_near};

    use super::*;

    #[test]
    fn a_record_is_a_star() {
        // Sirius: 104.08 degrees along the ecliptic and 39.6 degrees south of it.
        let mut bytes = Vec::new();
        for number in [104.08_f32.to_radians(), -39.6_f32.to_radians(), -1.44] {
            bytes.extend(number.to_le_bytes());
        }
        bytes.extend([20, 0]);
        bytes.extend([1, 2, 3]);
        let [sirius] = Star::read(&bytes)[..] else {
            panic!("one star, and a rest that is too short")
        };
        assert_near(sirius.direction, [-0.18745, -0.63742, 0.74736], 1e-4);
        assert_close(sirius.magnitude, -1.44, 1e-6);
        assert_eq!(sirius.spectrum, 20);
    }

    #[test]
    fn five_magnitudes_are_a_factor_of_a_hundred() {
        assert_close(light(1.0) / light(6.0), 100.0, 1e-12);
        assert_close(light(0.0), 1.0, 1e-15);
    }

    #[test]
    fn hot_stars_are_blue_and_cool_ones_are_red() {
        let color = |magnitude, spectrum| {
            StarBrightness::default().color(&Star {
                direction: DVec3::X,
                magnitude,
                spectrum,
            })
        };
        let [red, _, blue] = color(3.0, 5);
        assert!(blue > red);
        let [red, _, blue] = color(3.0, 60);
        assert!(red > blue);
        // The limits of the brightness.
        assert_eq!(color(-1.0, 30), [1.0; 3]);
        for part in color(8.0, 30) {
            assert_close(part, 0.1, 1e-12);
        }
        // Halfway between them the brightness is the geometric mean.
        for part in color(5.0, 30) {
            assert_close(part, 0.1_f64.sqrt(), 1e-12);
        }
    }
}
