//! The state of a ship in the numbers that people can type.
//!
//! Port of: Src/Plugin/ScnEditor/Editor.cpp
//! Not ported: the elements of another date than that of the simulation
//!
//! Every page of the scenario editor shows the same state in other coordinates.

use std::f64::consts::PI;

use glam::{DQuat, DVec3};

use crate::elements::{Elements, Orbit};
use crate::frames::Place;
use crate::gravity::StateVector;
use crate::system::Spin;

// ANCHOR: axes
/// The axes in which somebody looks at a ship near a body. C++: the list `IDC_FRM`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Axes {
    /// Those of the ecliptic, as in a scenario.
    Ecliptic,
    /// Those of the equator. They do not turn with the body. The inclination of a ship near
    /// a planet is usually given in them.
    #[default]
    Equator,
    /// Those of the ground, which turn with the body.
    Ground,
}

impl Axes {
    /// All of them.
    pub const ALL: [Self; 3] = [Self::Ecliptic, Self::Equator, Self::Ground];

    /// The turn that takes these axes to those of the ecliptic.
    fn rotation(self, spin: &Spin, date: f64) -> DQuat {
        match self {
            Self::Ecliptic => DQuat::IDENTITY,
            Self::Equator => spin.equator_at(date).rotation(),
            Self::Ground => spin.attitude_at(date),
        }
    }

    /// A state in these axes, from one in those of the ecliptic.
    pub fn view(self, state: StateVector, spin: &Spin, date: f64) -> StateVector {
        let back = self.rotation(spin, date).inverse();
        let position = back * state.position;
        let velocity = back * state.velocity;
        StateVector {
            position,
            velocity: velocity - self.drift(spin, position),
        }
    }

    /// The way back.
    pub fn state(self, seen: StateVector, spin: &Spin, date: f64) -> StateVector {
        let there = self.rotation(spin, date);
        let StateVector { position, velocity } = seen;
        StateVector {
            position: there * position,
            velocity: there * (velocity + self.drift(spin, position)),
        }
    }

    /// How fast the axes themselves move at a place.
    fn drift(self, spin: &Spin, place: DVec3) -> DVec3 {
        match self {
            Self::Ground => spin.velocity_of_ground(place),
            Self::Ecliptic | Self::Equator => DVec3::ZERO,
        }
    }
}
// ANCHOR_END: axes

// ANCHOR: conic
/// An orbit in six numbers that all exist for every orbit: ellipses, hyperbolas, and the
/// parabola between them. Angles are in radians.
// DIVERGES: the original's page has the semi-major axis and the mean longitude. On a
// parabola the first is infinite and the second has no meaning, so the original changes an
// eccentricity of 1 to 1.0000001.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Conic {
    /// The distance of the lowest point from the center of the body, in meters.
    pub lowest: f64,
    /// The eccentricity.
    pub eccentricity: f64,
    /// The angle between the orbit and the plane of reference.
    pub inclination: f64,
    /// The longitude of the ascending node.
    pub node: f64,
    /// The angle from there to the lowest point.
    pub argument: f64,
    /// The angle from the lowest point to the ship: the true anomaly.
    pub anomaly: f64,
}
// ANCHOR_END: conic

// ANCHOR: from_state
impl Conic {
    /// The orbit of a ship around a body with the gravitational parameter `mu`.
    pub fn from_state(state: StateVector, mu: f64) -> Self {
        let orbit = Orbit::from_state(state, mu);
        let Elements {
            eccentricity,
            inclination,
            node,
            periapsis,
            ..
        } = orbit.elements;
        let latus_rectum = state.angular_momentum().length_squared() / mu;
        Self {
            lowest: latus_rectum / (1.0 + eccentricity),
            eccentricity,
            inclination,
            node,
            argument: periapsis - node,
            anomaly: orbit.anomaly_toward(state.position),
        }
    }

    /// The state of the ship. Returns `None` if there is no such orbit, or no such place on
    /// it.
    pub fn state(&self, mu: f64) -> Option<StateVector> {
        let Self {
            lowest,
            eccentricity,
            inclination,
            node,
            argument,
            anomaly,
        } = *self;
        let is_there = 1.0 + eccentricity * anomaly.cos() > 1e-9;
        if !(lowest > 0.0 && eccentricity >= 0.0 && is_there) {
            return None;
        }
        // Only the shape counts here, and not how long a revolution takes. So the
        // semi-major axis can be any number.
        let elements = Elements {
            semi_major_axis: lowest,
            eccentricity,
            inclination,
            node,
            periapsis: node + argument,
            mean_longitude: 0.0,
        };
        let mut orbit = Orbit::new(elements, mu);
        orbit.semi_latus_rectum = lowest * (1.0 + eccentricity);
        Some(orbit.state_at_true_anomaly(anomaly))
    }
}
// ANCHOR_END: from_state

// ANCHOR: highest
impl Conic {
    /// The distance of the highest point from the center, if there is one.
    pub fn highest(&self) -> Option<f64> {
        let e = self.eccentricity;
        (e < 1.0).then_some(self.lowest * (1.0 + e) / (1.0 - e))
    }

    /// The same plane with another lowest and highest point. If somebody types them the
    /// wrong way round, the lowest one is still the lowest.
    pub fn between(self, one: f64, other: f64) -> Self {
        let (lowest, highest) = (one.min(other), one.max(other));
        Self {
            lowest,
            eccentricity: (highest - lowest) / (highest + lowest),
            ..self
        }
    }
}
// ANCHOR_END: highest

// ANCHOR: above
/// A ship over the ground: where it is, and how it moves there.
/// C++: the polar coordinates of `EditorTab_Statevec`.
// DIVERGES: the original shows how fast the angles change, in degrees per second. Here it
// is meters per second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Above {
    /// The longitude, the latitude and the distance from the center.
    pub place: Place,
    /// To the east, up and to the north, in m/s, as somebody on the ground sees it.
    pub velocity: DVec3,
}

impl Above {
    /// From a state in the axes of the ground.
    pub fn new(seen: StateVector) -> Self {
        let place = Place::from(seen.position);
        let horizon = place.horizon();
        Self {
            place,
            velocity: horizon.direction_from_parent(seen.velocity),
        }
    }

    /// The state in the axes of the ground.
    pub fn seen(&self) -> StateVector {
        StateVector {
            position: self.place.into(),
            velocity: self.place.horizon().direction_to_parent(self.velocity),
        }
    }

    /// The speed over the ground, and its direction from north to east in radians.
    pub fn course(&self) -> (f64, f64) {
        let DVec3 {
            x: east, z: north, ..
        } = self.velocity;
        (east.hypot(north), east.atan2(north))
    }
}
// ANCHOR_END: above

/// An angle from -180 to 180 degrees, for people who read it.
pub fn signed_degrees(angle: f64) -> f64 {
    ((angle + PI).rem_euclid(2.0 * PI) - PI).to_degrees()
}

#[cfg(test)]
mod tests {
    use orbiter_golden::assert_near;

    use super::*;

    const MU: f64 = 3.986e14;

    fn conic(eccentricity: f64) -> Conic {
        Conic {
            lowest: 7e6,
            eccentricity,
            inclination: 0.7,
            node: 1.2,
            argument: 2.0,
            anomaly: 0.9,
        }
    }

    fn assert_same(one: StateVector, other: StateVector) {
        assert_near(one.position, other.position.into(), 1e-12);
        assert_near(one.velocity, other.velocity.into(), 1e-12);
    }

    #[test]
    fn every_orbit_comes_back() {
        for eccentricity in [0.0, 1e-3, 0.5, 0.999_999, 1.0, 1.000_001, 3.0] {
            let conic = conic(eccentricity);
            let state = conic.state(MU).expect("an orbit");
            let again = Conic::from_state(state, MU);
            assert!((again.lowest / conic.lowest - 1.0).abs() < 1e-12);
            assert!((again.eccentricity - eccentricity).abs() < 1e-12);
            assert_same(again.state(MU).expect("an orbit"), state);
        }
    }

    #[test]
    fn a_parabola_has_the_speed_of_escape() {
        let state = conic(1.0).state(MU).expect("a parabola");
        let escape = (2.0 * MU / state.position.length()).sqrt();
        assert!((state.velocity.length() / escape - 1.0).abs() < 1e-14);
    }

    #[test]
    fn a_closed_orbit_is_the_one_of_the_elements() {
        let conic = conic(0.2);
        let elements = Elements {
            semi_major_axis: conic.lowest / 0.8,
            eccentricity: 0.2,
            inclination: conic.inclination,
            node: conic.node,
            periapsis: conic.node + conic.argument,
            mean_longitude: 0.0,
        };
        let orbit = Orbit::new(elements, MU);
        let expected = orbit.state_at_true_anomaly(conic.anomaly);
        assert_same(conic.state(MU).expect("an orbit"), expected);
        assert_eq!(conic.highest(), orbit.apoapsis_distance());
    }

    #[test]
    fn nobody_is_where_the_orbit_does_not_go() {
        // The branches of this hyperbola open at 109.5 degrees.
        let far = Conic {
            anomaly: 110.0_f64.to_radians(),
            ..conic(3.0)
        };
        assert_eq!(far.state(MU), None);
        let through_the_center = Conic {
            lowest: 0.0,
            ..conic(0.5)
        };
        assert_eq!(through_the_center.state(MU), None);
        assert_eq!(conic(f64::NAN).state(MU), None);
    }

    #[test]
    fn two_heights_make_an_orbit() {
        let conic = conic(0.0).between(9e6, 8e6);
        assert_eq!(conic.lowest, 8e6);
        let highest = conic.highest().expect("a closed orbit");
        assert!((highest - 9e6).abs() < 1e-6);
        // The ship is still in the same direction.
        assert_eq!(conic.anomaly, 0.9);
    }

    #[test]
    fn all_axes_lead_back() {
        let spin = Spin {
            obliquity: 0.4,
            node: 0.3,
            period: 86_164.1,
            ..Spin::default()
        };
        let state = conic(0.1).state(MU).expect("an orbit");
        for axes in Axes::ALL {
            let seen = axes.view(state, &spin, 61_000.3);
            assert_same(axes.state(seen, &spin, 61_000.3), state);
        }
        let seen = Axes::Ground.view(state, &spin, 61_000.3);
        assert_same(Above::new(seen).seen(), seen);
    }

    #[test]
    fn whoever_stands_does_not_move() {
        let spin = Spin {
            obliquity: 0.4,
            period: 86_164.1,
            ..Spin::default()
        };
        let place = DVec3::new(4e6, 3e6, 4e6);
        let attitude = spin.attitude_at(61_000.0);
        let standing = StateVector {
            position: attitude * place,
            velocity: attitude * spin.velocity_of_ground(place),
        };
        let above = Above::new(Axes::Ground.view(standing, &spin, 61_000.0));
        assert!(above.velocity.length() < 1e-9, "{}", above.velocity);
        // Seen from the stars it moves with the ground, to the east.
        let seen = Axes::Equator.view(standing, &spin, 61_000.0);
        let (speed, course) = Above::new(seen).course();
        assert!((speed - 412.5).abs() < 1.0, "{speed}");
        assert!((course.to_degrees() - 90.0).abs() < 1e-9);
    }

    #[test]
    fn angles_are_near_zero() {
        assert_eq!(signed_degrees(0.0), 0.0);
        assert!((signed_degrees(1.5 * PI) + 90.0).abs() < 1e-12);
    }
}
