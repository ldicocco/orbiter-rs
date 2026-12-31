//! How a planet turns: around its axis in a day, and with its axis in thousands of years.
//!
//! Port of: Src/Orbiter/Celbody.cpp
//! Not ported: the turn between the node on the plane of precession and that on the
//!   ecliptic (`rotation_off`), which disappears when the turns are multiplied as they are

use std::f64::consts::TAU;

use glam::{DQuat, DVec3};

use crate::constants::DAY;
use crate::frames::turn;
use crate::system::Spin;

// ANCHOR: equator
/// The plane of an equator, or any other plane, against a plane of reference.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Equator {
    /// The longitude of the node where the equator goes below the plane of reference, in
    /// radians. (The ascending node of an orbit is the other one.)
    pub node: f64,
    /// The angle between the planes, in radians.
    pub obliquity: f64,
}

impl Equator {
    /// The turn that takes the plane of reference to this one: x goes to the node, and y
    /// to the pole. C++: `R_ecl`, `R_ref`.
    pub fn rotation(self) -> DQuat {
        turn(DVec3::Y * self.node) * turn(-DVec3::X * self.obliquity)
    }

    /// The equator that belongs to an axis.
    pub fn from_axis(axis: DVec3) -> Self {
        Self {
            node: (-axis.x).atan2(axis.z),
            obliquity: axis.x.hypot(axis.z).atan2(axis.y),
        }
    }
}
// ANCHOR_END: equator

// ANCHOR: spin
impl Spin {
    /// The axes of the body at a date: x points to its prime meridian and y to its north
    /// pole. C++: `CelestialBody::UpdatePrecession`, `UpdateRotation`.
    pub fn attitude_at(&self, date: f64) -> DQuat {
        let precession = Equator {
            node: self.precession_node,
            obliquity: self.precession_obliquity,
        };
        precession.rotation()
            * self.equator_on_precession(date).rotation()
            * turn(DVec3::Y * self.angle_at(date))
    }

    /// The equator, seen from the plane on which its node moves.
    fn equator_on_precession(&self, date: f64) -> Equator {
        Equator {
            node: self.node + self.precession_rate() * (date - self.node_date) * DAY,
            obliquity: self.obliquity,
        }
    }

    /// The angle on the equator from its node to the prime meridian, in radians.
    pub fn angle_at(&self, date: f64) -> f64 {
        let turns = (date - self.epoch) * DAY / self.period;
        // The period counts from star to star, and the node moves among the stars.
        let node = self.equator_on_precession(date).node - self.node;
        self.offset + turns.fract() * TAU - node * self.obliquity.cos()
    }

    /// The equator against the ecliptic of J2000.
    pub fn equator_at(&self, date: f64) -> Equator {
        Equator::from_axis(self.attitude_at(date) * DVec3::Y)
    }

    /// The velocity of a place that turns with the body, in the axes of the body.
    pub fn velocity_of_ground(&self, place: DVec3) -> DVec3 {
        self.rate() * DVec3::new(-place.z, 0.0, place.x)
    }
}
// ANCHOR_END: spin

#[cfg(test)]
mod tests {
    use glam::DMat3;
    use orbiter_golden::{assert_close, cases, number, numbers, section};

    use super::*;
    use crate::constants::MJD_J2000;

    const EARTH: Spin = Spin {
        period: 86_164.101_32,
        offset: 4.889_487_54,
        epoch: MJD_J2000,
        obliquity: 0.409_092_802_3,
        node: 0.0,
        node_date: MJD_J2000,
        precession_period: -9_413_040.4,
        precession_obliquity: 0.0,
        precession_node: 0.0,
    };

    #[test]
    fn all_bodies_turn_like_those_of_the_original() {
        for body in cases(&section("planets", "rotation")) {
            let [
                period,
                offset,
                obliquity,
                node,
                node_date,
                precession_period,
                precession_obliquity,
                precession_node,
                epoch,
            ] = numbers(&body["params"]);
            let spin = Spin {
                period,
                offset,
                epoch,
                obliquity,
                node,
                node_date,
                precession_period,
                precession_obliquity,
                precession_node,
            };
            for case in cases(&body["cases"]) {
                let date = number(&case["mjd0"]) + number(&case["seconds"]) / DAY;
                let ours = DMat3::from_quat(spin.attitude_at(date));
                // The original's matrix is written row by row.
                let golden =
                    DMat3::from_cols_array(&numbers(&case["matrix"])).transpose();
                assert!(
                    ours.abs_diff_eq(golden, 1e-9),
                    "{}: {ours} is not {golden}",
                    body["name"]
                );
                let equator = spin.equator_at(date);
                let golden = number(&case["obliquity"]);
                assert!((equator.obliquity - golden).abs() < 1e-12);
                if golden > 0.0 {
                    let difference = equator.node - number(&case["node"]);
                    assert!(difference.sin().abs() < 1e-10);
                }
            }
        }
    }

    #[test]
    fn an_axis_belongs_to_its_equator() {
        let equator = Equator {
            node: 0.7,
            obliquity: 0.4,
        };
        let axis = equator.rotation() * DVec3::Y;
        let back = Equator::from_axis(axis);
        assert_close(back.node, equator.node, 1e-14);
        assert_close(back.obliquity, equator.obliquity, 1e-14);
        // The node is in both planes.
        let node = equator.rotation() * DVec3::X;
        assert!(node.y.abs() < 1e-16);
    }

    #[test]
    fn the_ground_moves_as_the_attitude_says() {
        let place = DVec3::new(3e6, 4e6, -4e6);
        let at = |date: f64| EARTH.attitude_at(date) * place;
        let step = 10.0;
        let date = 61_402.0;
        let measured = (at(date + step / DAY) - at(date - step / DAY)) / (2.0 * step);
        let ours = EARTH.attitude_at(date) * EARTH.velocity_of_ground(place);
        assert!((measured - ours).length() < 1e-3, "{measured} {ours}");
    }

    #[test]
    fn the_sun_is_high_in_june() {
        // On 21 June 2026 the Sun is in the longitude 90°, on the side of the north pole.
        let pole = EARTH.attitude_at(61_212.0) * DVec3::Y;
        let to_sun = DVec3::Z;
        assert_close(pole.dot(to_sun).asin().to_degrees(), 23.44, 1e-3);
    }
}
