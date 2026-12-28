//! The pull of a round body, and what does not change while a ship falls around it.
//!
//! Port of: Src/Orbiter/Psys.cpp, Src/Orbiter/Vecmat.h, Src/Orbiter/Celbody.cpp
//! Not ported: the positions of the bodies inside a step (`InterpolatePosition`), which come
//!   with the world made of entities (Volume 1, Chapter 17)

use std::ops::{Add, Mul, Sub};

use glam::{DQuat, DVec3};

// ANCHOR: pull
/// The acceleration toward a round body with the gravitational parameter `mu`, for a ship
/// that sees the body at `offset`. C++: `SingleGacc`.
pub fn pull(offset: DVec3, mu: f64) -> DVec3 {
    let distance = offset.length();
    offset * (mu / (distance * distance * distance))
}
// ANCHOR_END: pull

// ANCHOR: state
/// Where a ship is and how fast it moves, relative to the body that it falls around.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StateVector {
    /// The position, in meters.
    pub position: DVec3,
    /// The velocity, in meters per second.
    pub velocity: DVec3,
}

impl StateVector {
    /// The energy per kilogram, in J/kg. Negative if the ship cannot escape.
    pub fn energy(&self, mu: f64) -> f64 {
        self.velocity.length_squared() / 2.0 - mu / self.position.length()
    }

    /// The angular momentum per kilogram, in m²/s. Orbiter's axes are left-handed, so the
    /// factors have changed places (Chapter 2). C++: `Elements::HVec`.
    pub fn angular_momentum(&self) -> DVec3 {
        self.velocity.cross(self.position)
    }

    /// The vector that points to the lowest point of the orbit and is as long as the
    /// eccentricity.
    pub fn eccentricity(&self, mu: f64) -> DVec3 {
        let Self { position, velocity } = *self;
        let radial = velocity.length_squared() / mu - position.length().recip();
        position * radial - velocity * (position.dot(velocity) / mu)
    }
}
// ANCHOR_END: state

// ANCHOR: polar
impl StateVector {
    /// The state from longitude, latitude and distance, and from their rates.
    /// C++: `Pol2Crt`.
    pub fn from_polar(polar: DVec3, rates: DVec3) -> Self {
        let (sin_l, cos_l) = polar.x.sin_cos();
        let (sin_b, cos_b) = polar.y.sin_cos();
        // Three directions: away from the Sun, north, and forward in longitude.
        let outward = DVec3::new(cos_b * cos_l, sin_b, cos_b * sin_l);
        let north = DVec3::new(-sin_b * cos_l, cos_b, -sin_b * sin_l);
        let forward = DVec3::new(-sin_l, 0.0, cos_l);
        let distance = polar.z;
        Self {
            position: outward * distance,
            velocity: outward * rates.z
                + north * (distance * rates.y)
                + forward * (distance * cos_b * rates.x),
        }
    }
}
// ANCHOR_END: polar

/// Three numbers for the position and three for the velocity.
impl From<[f64; 6]> for StateVector {
    fn from([x, y, z, vx, vy, vz]: [f64; 6]) -> Self {
        Self {
            position: DVec3::new(x, y, z),
            velocity: DVec3::new(vx, vy, vz),
        }
    }
}

// ANCHOR: sums
/// The state for the parent's parent, from that for the parent and that of the parent.
impl Add for StateVector {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            position: self.position + other.position,
            velocity: self.velocity + other.velocity,
        }
    }
}

/// The state as another body sees it.
impl Sub for StateVector {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self {
            position: self.position - other.position,
            velocity: self.velocity - other.velocity,
        }
    }
}

/// A state times a mass, or a part of a mass, for the center of mass.
impl Mul<f64> for StateVector {
    type Output = Self;

    fn mul(self, factor: f64) -> Self {
        Self {
            position: self.position * factor,
            velocity: self.velocity * factor,
        }
    }
}

/// A state turned with its axes.
impl Mul<StateVector> for DQuat {
    type Output = StateVector;

    fn mul(self, state: StateVector) -> StateVector {
        StateVector {
            position: self * state.position,
            velocity: self * state.velocity,
        }
    }
}
// ANCHOR_END: sums

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_close, cases, number, numbers, section};

    use super::*;

    #[test]
    fn the_pull_of_the_earth_at_the_ground() {
        let down = pull(DVec3::new(0.0, -6.371_01e6, 0.0), 3.986_004_418e14);
        assert_close(down.y, -9.820_22, 1e-6);
        assert_eq!([down.x, down.z], [0.0, 0.0]);
    }

    #[test]
    fn the_invariants_are_those_of_the_originals_elements() {
        for case in cases(&section("math", "calculate")) {
            let state = StateVector {
                position: numbers(&case["R"]).into(),
                velocity: numbers(&case["V"]).into(),
            };
            let mu = number(&case["mu"]);
            let a = number(&case["a"]);
            let p = number(&case["p"]);
            assert_close(state.energy(mu), -mu / (2.0 * a), 1e-14);
            assert_close(state.angular_momentum().length(), (mu * p).sqrt(), 1e-14);
            assert_close(state.eccentricity(mu).length(), number(&case["e"]), 1e-13);
        }
    }
}
