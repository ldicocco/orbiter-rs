//! A small catalogue of the solar system, for programs that need no data files.
//!
//! New: the original reads every body from its configuration file, and so will this port
//!   (Volume 1, Chapter 10). The masses, radii and periods of rotation here are copied
//!   from those files; `tests/catalogue.rs` compares them.

use crate::constants::{ASTRONOMICAL_UNIT, GRAVITATIONAL_CONSTANT};

/// A star, a planet or a moon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    /// The name, as in the original's configuration files.
    pub name: &'static str,
    /// The mass, in kilograms.
    pub mass: f64,
    /// The mean radius, in meters.
    pub radius: f64,
    /// The sidereal period of rotation, in seconds; negative if it turns backward.
    pub rotation: f64,
    /// The mean orbit, for everything but the Sun.
    pub orbit: Option<MeanOrbit>,
}

/// The size and shape of an orbit, without its place in space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeanOrbit {
    /// The name of the body in the middle.
    pub around: &'static str,
    /// The semi-major axis, in meters.
    pub semi_major_axis: f64,
    /// The eccentricity.
    pub eccentricity: f64,
}

// ANCHOR: derived
impl Body {
    /// The gravitational parameter μ = GM, in m³/s².
    pub fn mu(&self) -> f64 {
        GRAVITATIONAL_CONSTANT * self.mass
    }

    /// The acceleration of gravity at the mean radius, in m/s².
    pub fn surface_gravity(&self) -> f64 {
        self.mu() / self.radius.powi(2)
    }

    /// The speed that is enough to leave from the surface forever, in m/s.
    pub fn escape_speed(&self) -> f64 {
        (2.0 * self.mu() / self.radius).sqrt()
    }

    /// The speed of a circular orbit at `altitude` meters, in m/s.
    pub fn circular_speed(&self, altitude: f64) -> f64 {
        (self.mu() / (self.radius + altitude)).sqrt()
    }

    /// The period of a circular orbit at `altitude` meters, in seconds.
    pub fn circular_period(&self, altitude: f64) -> f64 {
        std::f64::consts::TAU * (self.radius + altitude) / self.circular_speed(altitude)
    }

    /// The radius of the sphere of influence in the orbit around `center`, in meters.
    pub fn sphere_of_influence(&self, center: &Body) -> Option<f64> {
        let orbit = self.orbit.filter(|orbit| orbit.around == center.name)?;
        Some(orbit.semi_major_axis * (self.mass / center.mass).powf(0.4))
    }
}
// ANCHOR_END: derived

/// Finds a body by its name.
pub fn find(name: &str) -> Option<&'static Body> {
    BODIES.iter().find(|body| body.name == name)
}

const fn planet(
    name: &'static str,
    [mass, radius, rotation]: [f64; 3],
    [semi_major_axis_au, eccentricity]: [f64; 2],
) -> Body {
    Body {
        name,
        mass,
        radius,
        rotation,
        orbit: Some(MeanOrbit {
            around: "Sun",
            semi_major_axis: semi_major_axis_au * ASTRONOMICAL_UNIT,
            eccentricity,
        }),
    }
}

const fn moon(
    name: &'static str,
    around: &'static str,
    [mass, radius, rotation]: [f64; 3],
    [semi_major_axis, eccentricity]: [f64; 2],
) -> Body {
    Body {
        name,
        mass,
        radius,
        rotation,
        orbit: Some(MeanOrbit {
            around,
            semi_major_axis,
            eccentricity,
        }),
    }
}

/// The Sun, the planets and the large moons.
///
/// The planets' orbits are the mean elements of J2000 in E. M. Standish's table of
/// approximate positions (JPL); those of the moons are mean values, rounded.
#[rustfmt::skip]
pub const BODIES: &[Body] = &[
    Body { name: "Sun", mass: 1.988_919_444_4e30, radius: 6.96e8, rotation: 0.0, orbit: None },
    planet("Mercury", [3.301_880e23, 2.4394e6, 5_067_034.512], [0.387_099_27, 0.205_635_93]),
    planet("Venus", [4.868_553_74e24, 6.051_84e6, -20_996_797.02], [0.723_335_66, 0.006_776_72]),
    planet("Earth", [5.973_698_968e24, 6.371_01e6, 86_164.101_32], [1.000_002_61, 0.016_711_23]),
    planet("Mars", [6.418_542e23, 3.39e6, 88_642.664_35], [1.523_710_34, 0.093_394_10]),
    planet("Jupiter", [1.898_611_1e27, 6.9911e7, 13_500.3], [5.202_887_00, 0.048_386_24]),
    planet("Saturn", [5.684_627_2e26, 5.8232e7, 38_362.400_04], [9.536_675_94, 0.053_861_79]),
    planet("Uranus", [8.683_205_4e25, 2.5362e7, -62_064.0], [19.189_164_64, 0.047_257_44]),
    planet("Neptune", [1.024_569e26, 2.4624e7, 57_996.0], [30.069_922_76, 0.008_590_48]),
    moon("Moon", "Earth", [7.347_673_176_382_784e22, 1.738e6, 2_360_588.15], [3.844e8, 0.0549]),
    moon("Io", "Jupiter", [8.933e22, 1.821e6, 152_853.506], [4.218e8, 0.004]),
    moon("Europa", "Jupiter", [4.797e22, 1.565e6, 306_822.042_6], [6.711e8, 0.009]),
    moon("Ganymede", "Jupiter", [1.482e23, 2.634e6, 618_153.392], [1.0704e9, 0.001]),
    moon("Callisto", "Jupiter", [1.076e23, 2.403e6, 1_441_931.166], [1.8827e9, 0.007]),
    moon("Titan", "Saturn", [1.35e23, 2.575e6, 1_377_686.736], [1.2219e9, 0.029]),
    moon("Triton", "Neptune", [2.14e22, 1.3525e6, -507_760.19], [3.5499e8, 0.0004]),
];

#[cfg(test)]
mod tests {
    use orbiter_golden::assert_close;

    use super::*;

    #[test]
    fn every_orbit_goes_around_a_body_of_the_catalogue() {
        for orbit in BODIES.iter().filter_map(|body| body.orbit) {
            assert!(find(orbit.around).is_some(), "{} is missing", orbit.around);
        }
    }

    #[test]
    fn earth_has_its_well_known_numbers() {
        let earth = find("Earth").unwrap();
        assert_close(earth.surface_gravity(), 9.82, 1e-3);
        assert_close(earth.escape_speed(), 11_186.0, 1e-3);
        assert_close(earth.circular_period(400e3) / 60.0, 92.4, 2e-3);
        let influence = earth.sphere_of_influence(find("Sun").unwrap()).unwrap();
        assert_close(influence, 9.25e8, 1e-3);
    }

    #[test]
    fn a_sphere_of_influence_belongs_to_one_center() {
        let [moon, sun] = ["Moon", "Sun"].map(|name| find(name).unwrap());
        assert_eq!(moon.sphere_of_influence(sun), None);
    }
}
