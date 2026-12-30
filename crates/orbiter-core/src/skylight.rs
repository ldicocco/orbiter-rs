//! The light in the air of a planet: what the air takes from the Sun, and what it sends
//! to the eye.
//!
//! New: the original has colors for every planet instead, which its authors chose by eye
//!   (`AtmColor0`, `AtmHazeColor`, `AtmFogParam` and others), and leaves the rest to the
//!   graphics client.
//!
//! Light is three numbers here, one for each color of the screen. A place in the air is
//! an altitude, and a direction is the cosine of its angle from the vertical: more is
//! not needed, because the air is the same all around the planet.

use std::f64::consts::PI;

use glam::DVec3;

use crate::atmosphere::Atmosphere;

mod bending;
mod tables;

pub use bending::Eclipse;
pub use tables::{Sky, Steps, SunAt, Table, Veil};

// ANCHOR: colors
/// Three numbers for red, green and blue light.
pub type Colors = DVec3;

/// The wavelengths that stand for the three colors, in micrometers.
pub const WAVELENGTHS: [f64; 3] = [0.680, 0.550, 0.440];

/// How bright a light is for the eye, which sees green best.
pub fn brightness(light: Colors) -> f64 {
    light.dot(DVec3::new(0.2126, 0.7152, 0.0722))
}
// ANCHOR_END: colors

// ANCHOR: gas
/// Molecules in a cubic meter at 15 °C and one atmosphere.
const STANDARD_MOLECULES: f64 = 2.546_899e25;
/// In joules per kelvin.
const BOLTZMANN: f64 = 1.380_649e-23;

/// What the molecules of an atmosphere are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gas {
    /// Nitrogen and oxygen. Nitrogen alone scatters almost the same.
    Air,
    /// The air of Venus and Mars.
    CarbonDioxide,
}

impl Gas {
    /// How much slower than in a vacuum light is at 15 °C and one atmosphere: the
    /// refractive index minus 1. The wavelength is in micrometers.
    pub fn refractivity(self, wavelength: f64) -> f64 {
        let inverse = wavelength.powi(-2);
        1e-8 * match self {
            // Peck and Reeder, 1972.
            Self::Air => {
                8060.51
                    + 2_480_990.0 / (132.274 - inverse)
                    + 17_455.7 / (39.329_57 - inverse)
            }
            // Owens, 1967.
            Self::CarbonDioxide => {
                22_822.1
                    + 117.8 * inverse
                    + 2_406_030.0 / (130.0 - inverse)
                    + 15_997.0 / (38.9 - inverse)
            }
        }
    }

    /// The area with which a molecule stands in the way of light, in square meters.
    pub fn cross_section(self, wavelength: f64) -> f64 {
        // Molecules are not round, and those that lie across scatter a little more.
        let not_round = match self {
            Self::Air => 1.049,
            Self::CarbonDioxide => 1.15,
        };
        let square = (1.0 + self.refractivity(wavelength)).powi(2);
        let bending = (square - 1.0) / (square + 2.0);
        let length = wavelength * 1e-6;
        24.0 * PI.powi(3) * not_round * bending.powi(2)
            / (length.powi(4) * STANDARD_MOLECULES.powi(2))
    }
}
// ANCHOR_END: gas

// ANCHOR: part
/// How the density of something in the air changes with the altitude.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spread {
    /// It thins out: over this height by the factor e.
    Thinning(f64),
    /// A layer, densest in the middle, with nothing left at the distance `half`.
    Layer {
        /// The altitude at which it is densest.
        middle: f64,
        /// Half of its thickness.
        half: f64,
    },
}

impl Spread {
    /// The density as a part of that on the ground, or in the middle of the layer.
    pub fn density(self, altitude: f64) -> f64 {
        match self {
            Self::Thinning(height) => (-altitude / height).exp(),
            Self::Layer { middle, half } => {
                (1.0 - (altitude - middle).abs() / half).max(0.0)
            }
        }
    }
}

/// One of the things of which the air is made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    /// How much of the light it turns away on a meter, where it is densest.
    pub scattering: Colors,
    /// How much it swallows.
    pub absorption: Colors,
    /// How strongly it prefers to send light straight on: from 0 to 1.
    pub forward: Colors,
    /// Where it is.
    pub spread: Spread,
}

impl Part {
    /// The light that is lost on a meter, for whatever reason.
    pub fn extinction(&self) -> Colors {
        self.scattering + self.absorption
    }
}
// ANCHOR_END: part

// ANCHOR: phase
/// The part of the scattered light that goes into a direction, per steradian (Cornette
/// and Shanks, 1992). For `forward` = 0 it is what Rayleigh found for molecules.
pub fn phase(forward: Colors, cosine: f64) -> Colors {
    let square = forward * forward;
    let ahead = (DVec3::ONE + square - 2.0 * cosine * forward).powf(1.5);
    let sides = 3.0 / (8.0 * PI) * (1.0 + cosine * cosine);
    sides * (DVec3::ONE - square) / ((2.0 + square) * ahead)
}
// ANCHOR_END: phase

// ANCHOR: mixture
/// The air of a planet as light sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mixture {
    /// The mean radius of the planet, in meters.
    pub radius: f64,
    /// The altitude above which nobody sees the air any more.
    pub top: f64,
    /// The part of the light that the ground sends back.
    pub ground: Colors,
    /// Molecules, dust or drops, and whatever else there is.
    pub parts: [Part; 3],
    /// How much slower than in a vacuum green light is on the ground.
    pub refractivity: f64,
}

impl Mixture {
    /// The air of a body, if there is enough of it to be seen. The gravity on the
    /// ground is in m/s².
    ///
    /// The molecules follow from the density. What floats between them is known only
    /// for a few planets.
    pub fn of(
        planet: &str,
        air: &Atmosphere,
        radius: f64,
        gravity: f64,
    ) -> Option<Self> {
        // Four of these have no ground, and their pictures show the clouds. The air of
        // Venus is so thick that no ray gets through, and light only seeps from place
        // to place: nothing here can compute that.
        const HIDDEN: [&str; 5] = ["Venus", "Jupiter", "Saturn", "Uranus", "Neptune"];
        /// In pascals.
        const LEAST: f64 = 100.0;
        let ground = air.on_the_ground();
        if ground.pressure < LEAST || HIDDEN.contains(&planet) {
            return None;
        }
        // A light gas has a large gas constant.
        let molecule = if air.gas_constant < 230.0 {
            Gas::CarbonDioxide
        } else {
            Gas::Air
        };
        // The mass of a molecule is the same as k divided by the gas constant.
        let molecules = ground.density * air.gas_constant / BOLTZMANN;
        // With this height the column has the weight that the pressure asks for.
        let height = ground.pressure / (ground.density * gravity);
        let nothing = Part {
            scattering: DVec3::ZERO,
            absorption: DVec3::ZERO,
            forward: DVec3::ZERO,
            spread: Spread::Thinning(height),
        };
        let gas = Part {
            scattering: molecules
                * DVec3::from(
                    WAVELENGTHS.map(|wavelength| molecule.cross_section(wavelength)),
                ),
            ..nothing
        };
        let (haze, layer) = match planet {
            "Earth" => (HAZE, OZONE),
            "Mars" => (DUST, nothing),
            "Titan" => (SMOG, nothing),
            _ => (nothing, nothing),
        };
        Some(Self {
            radius,
            top: if planet == "Titan" {
                400e3
            } else {
                12.0 * height
            },
            ground: match planet {
                "Mars" => DVec3::new(0.30, 0.17, 0.09),
                _ => DVec3::splat(0.12),
            },
            parts: [gas, haze, layer],
            refractivity: molecule.refractivity(WAVELENGTHS[1]) * molecules
                / STANDARD_MOLECULES,
        })
    }
}
// ANCHOR_END: mixture

// ANCHOR: haze
/// Salt, water and dust over the sea on a clear day. They swallow a tenth of what they
/// stop.
const HAZE: Part = Part {
    scattering: DVec3::splat(20e-6),
    absorption: DVec3::splat(2.2e-6),
    forward: DVec3::splat(0.8),
    spread: Spread::Thinning(1200.0),
};

/// Ozone does not scatter, but it swallows orange light (after Hillaire, 2020).
const OZONE: Part = Part {
    scattering: DVec3::ZERO,
    absorption: DVec3::new(0.650e-6, 1.881e-6, 0.085e-6),
    forward: DVec3::ZERO,
    spread: Spread::Layer {
        middle: 25e3,
        half: 15e3,
    },
};

/// The dust of Mars. How much it scatters and swallows is from Schneegans and others,
/// 2024. Their exact directions need tables; here the preference for blue light ahead
/// is chosen so that the Sun has the blue glow of the photographs.
const DUST: Part = Part {
    scattering: DVec3::new(30.67e-6, 25.39e-6, 20.93e-6),
    absorption: DVec3::new(1.26e-6, 5.25e-6, 9.33e-6),
    forward: DVec3::new(0.62, 0.70, 0.80),
    // As well mixed as the gas.
    spread: Spread::Thinning(11.1e3),
};

/// The smog of Titan, which the Sun makes out of methane. The numbers are chosen: from
/// outside it is orange, and on the ground it is as dark as in a lit room.
const SMOG: Part = Part {
    scattering: DVec3::new(40e-6, 36e-6, 26e-6),
    absorption: DVec3::new(2e-6, 9e-6, 30e-6),
    forward: DVec3::splat(0.6),
    spread: Spread::Thinning(65e3),
};
// ANCHOR_END: haze

// ANCHOR: sight
/// A line of sight in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    /// The altitude of the eye, in meters.
    pub altitude: f64,
    /// The cosine of the angle between the direction and the vertical at the eye: 1 is
    /// up.
    pub up: f64,
}

impl Sight {
    /// The altitude after a way in this direction over a planet with this radius.
    pub fn altitude_after(self, way: f64, radius: f64) -> f64 {
        let from_center = radius + self.altitude;
        // The square of the distance from the center, without that of the radius. So the
        // small altitude does not drown in the large radius.
        let above = self.altitude * (2.0 * radius + self.altitude)
            + way * (2.0 * from_center * self.up + way);
        above / ((radius * radius + above).sqrt() + radius)
    }

    /// The two ways at which the line crosses the ball with this altitude, or `None` if
    /// it misses the ball. A way behind the eye is negative.
    pub fn crossings(self, altitude: f64, radius: f64) -> Option<[f64; 2]> {
        let middle = -(radius + self.altitude) * self.up;
        let above =
            (self.altitude - altitude) * (2.0 * radius + self.altitude + altitude);
        let square = middle * middle - above;
        (square >= 0.0).then(|| {
            // The product of both is `above`. Without a difference of large numbers:
            let far = middle + square.sqrt().copysign(middle);
            let near = if far == 0.0 { 0.0 } else { above / far };
            [far.min(near), far.max(near)]
        })
    }

    /// The way to the ground, or `None` if the line passes by.
    pub fn to_ground(self, radius: f64) -> Option<f64> {
        self.crossings(0.0, radius)
            .map(|[near, _]| near)
            .filter(|way| *way >= 0.0 && self.up < 0.0)
    }
}

impl Mixture {
    /// How much of everything is lost along a line: the optical depth. Light that has
    /// gone through an optical depth of 1 has lost all but one part in e.
    pub fn optical_depth(&self, sight: Sight, way: f64) -> Colors {
        /// More of them change only the sixth digit.
        const STEPS: u32 = 200;
        let lost = |part: f64| {
            // The steps are short at the beginning, where the air is thick.
            let altitude = sight.altitude_after(way * part * part, self.radius);
            let lost = self
                .parts
                .iter()
                .map(|part| part.spread.density(altitude) * part.extinction());
            lost.sum::<DVec3>() * 2.0 * part * way
        };
        // Simpson's rule: the ends once, and the middles four times.
        let width = 1.0 / f64::from(STEPS);
        (0..STEPS)
            .map(|step| {
                let [begin, middle, end] =
                    [0.0, 0.5, 1.0].map(|half| (f64::from(step) + half) * width);
                (lost(begin) + 4.0 * lost(middle) + lost(end)) * (width / 6.0)
            })
            .sum()
    }

    /// The part of the light that is left after a way.
    pub fn left(&self, sight: Sight, way: f64) -> Colors {
        (-self.optical_depth(sight, way)).exp()
    }
}
// ANCHOR_END: sight

#[cfg(test)]
mod tests {
    use orbiter_golden::assert_close;

    use super::*;
    use crate::atmosphere::AirSource;

    pub(super) fn earth() -> Mixture {
        let air = Atmosphere::by_name("EarthAtm2006").expect("a model of the original");
        Mixture::of("Earth", &air, 6.371_01e6, 9.82).expect("much air")
    }

    /// Bodhaine and others, 1999, Table 3. Their air has a little more carbon dioxide.
    #[test]
    fn molecules_of_air_scatter_as_measured() {
        let table = [
            (0.440, 1.1273e-30),
            (0.550, 4.5105e-31),
            (0.680, 1.9035e-31),
        ];
        for (wavelength, section) in table {
            assert_close(Gas::Air.cross_section(wavelength), section, 2e-3);
        }
    }

    #[test]
    fn all_scattered_light_goes_somewhere() {
        for forward in [0.0, 0.5, 0.8].map(DVec3::splat) {
            let rings = 20_000;
            let sum: DVec3 = (0..rings)
                .map(|ring| {
                    let cosine = 1.0 - (f64::from(ring) + 0.5) * 2.0 / f64::from(rings);
                    phase(forward, cosine) * 4.0 * PI / f64::from(rings)
                })
                .sum();
            assert_close(sum.x, 1.0, 1e-6);
        }
        // To the front and to the back twice as much as to the side.
        let [ahead, aside] =
            [1.0, 0.0].map(|cosine| phase(DVec3::ZERO, cosine).x * 16.0 * PI / 3.0);
        assert_close(ahead, 2.0, 1e-12);
        assert_close(aside, 1.0, 1e-12);
    }

    #[test]
    fn a_line_of_sight_leaves_and_arrives() {
        let radius = 6.4e6;
        let plane = Sight {
            altitude: 10e3,
            up: -0.02,
        };
        let way = plane.to_ground(radius);
        assert_eq!(way, None);
        let plane = Sight { up: -0.2, ..plane };
        let way = plane.to_ground(radius).expect("the ground");
        assert!(plane.altitude_after(way, radius).abs() < 1e-6);
        let [behind, ahead] = plane.crossings(100e3, radius).expect("two ways");
        assert!(behind < 0.0 && ahead > way);
        for way in [behind, ahead] {
            assert!((plane.altitude_after(way, radius) - 100e3).abs() < 1e-6);
        }
    }

    #[test]
    fn the_column_over_the_ground_is_known() {
        let earth = Mixture {
            parts: earth().parts.map(|part| Part {
                absorption: DVec3::ZERO,
                scattering: if part.forward == DVec3::ZERO {
                    part.scattering
                } else {
                    DVec3::ZERO
                },
                ..part
            }),
            ..earth()
        };
        let up = Sight {
            altitude: 0.0,
            up: 1.0,
        };
        let depth = earth.optical_depth(up, earth.top);
        // The same table of Bodhaine and others: one atmosphere at 45 degrees of
        // latitude.
        let table = [4.0963e-2, 9.7069e-2, 2.4261e-1];
        for (depth, measured) in depth.to_array().into_iter().zip(table) {
            assert_close(depth, measured, 5e-3);
        }
    }

    #[test]
    fn only_a_real_atmosphere_can_be_seen() {
        let air = |pressure| {
            AirSource {
                pressure: Some(pressure),
                density: Some(pressure / 8e4),
                ..AirSource::default()
            }
            .build(1.8)
            .expect("an atmosphere")
        };
        let mixture = |planet, pressure| Mixture::of(planet, &air(pressure), 2e6, 1.8);
        assert_eq!(mixture("Io", 1e-4), None);
        assert_eq!(mixture("Venus", 9e6), None);
        assert!(mixture("Pandora", 1e5).is_some());
    }
}
