//! How to meet another ship in its orbit.
//!
//! Port of: Src/Orbiter/MfdSync.cpp
//!
//! The original has the race around the planet inside of its instrument. The motion
//! near the target is new: the original leaves it to the pilot.

use std::f64::consts::TAU;

use glam::{DMat3, DVec3};

use crate::elements::Orbit;
use crate::gravity::StateVector;

// ANCHOR: phasing
/// An orbit on which a ship gets back to the place of its burn at the same time as another
/// ship, which was ahead of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Phasing {
    /// The change of speed, in m/s: negative is backward. The same burn in the other
    /// direction ends the race.
    pub burn: f64,
    /// The distance of the opposite side from the center, in meters.
    pub opposite: f64,
    /// The time until both meet, in seconds.
    pub time: f64,
}

impl Phasing {
    /// For two ships on the same circle, after so many revolutions of the one behind. The
    /// other one is ahead of it by the angle `lead`. If that is more than 232 degrees for
    /// each revolution, no orbit is short enough, and `burn` is not a number.
    pub fn new(mu: f64, radius: f64, lead: f64, revolutions: u32) -> Self {
        let speed = (mu / radius).sqrt();
        let part = 1.0 - lead / (TAU * f64::from(revolutions));
        let axis = radius * part.powf(2.0 / 3.0);
        Self {
            burn: (mu * (2.0 / radius - 1.0 / axis)).sqrt() - speed,
            opposite: 2.0 * axis - radius,
            time: f64::from(revolutions) * part * TAU * radius / speed,
        }
    }
}
// ANCHOR_END: phasing

// ANCHOR: crossings
/// The angles from the periapsis of the first orbit where both have the same distance from
/// the center. The periapsis of the second orbit is at the angle `turn`.
pub fn crossings(one: &Orbit, other: &Orbit, turn: f64) -> Option<[f64; 2]> {
    // On an orbit, 1/r is a wave around the circle. So is the difference of two of them:
    // height · cos(angle - top) + shift.
    let [p, q] = [one, other].map(|orbit| 1.0 / orbit.semi_latus_rectum);
    let [e, f] = [one, other].map(|orbit| orbit.elements.eccentricity);
    let (sin, cos) = turn.sin_cos();
    let (along, across) = (e * p - f * q * cos, -f * q * sin);
    let (height, top) = (along.hypot(across), across.atan2(along));
    let away = (-(p - q) / height).acos();
    // If one orbit is inside of the other, the arc cosine is not a number.
    away.is_finite().then_some([top + away, top - away])
}
// ANCHOR_END: crossings

// ANCHOR: relative
/// The axes of a ship in an orbit: x forward along the orbit, y away from the planet, and z
/// to the normal side. The matrix turns these axes into those of space.
pub fn orbit_axes(ship: StateVector) -> DMat3 {
    let up = ship.position.normalize();
    let normal = ship.angular_momentum().normalize();
    DMat3::from_cols(up.cross(normal), up, normal)
}

/// The motion of a ship as its target on a circular orbit sees it. The axes are
/// those of [`orbit_axes`] for the target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Relative {
    /// Where the ship is, in meters. Along the orbit this is the length of the arc.
    pub position: DVec3,
    /// How fast this changes, in m/s.
    pub velocity: DVec3,
}

impl Relative {
    /// From the motions of both around the planet.
    pub fn new(target: StateVector, ship: StateVector) -> Self {
        let radius = target.position.length();
        let to_axes = orbit_axes(target).transpose();
        let [place, motion] = [ship.position, ship.velocity].map(|v| to_axes * v);
        let distance = place.length();
        let climb = place.dot(motion) / distance;
        // The angles forward and to the side, as seen from the center, and their changes.
        let flat = place.x.hypot(place.y);
        let ahead = place.x.atan2(place.y);
        let ahead_rate = (motion.x * place.y - place.x * motion.y) / flat.powi(2);
        let aside = place.z.atan2(flat);
        let aside_rate = (motion.z - climb * place.z / distance) / flat;
        // The target turns around the planet, and it climbs if its orbit is not a circle.
        let rate = target.angular_momentum().length() / radius.powi(2);
        let rise = target.position.dot(target.velocity) / radius;
        Self {
            position: DVec3::new(radius * ahead, distance - radius, radius * aside),
            velocity: DVec3::new(
                radius * (ahead_rate - rate) + rise * ahead,
                climb - rise,
                radius * aside_rate + rise * aside,
            ),
        }
    }
}
// ANCHOR_END: relative

// ANCHOR: after
impl Relative {
    /// Where the ship is later, if no engine burns. The target flies around the planet with
    /// `rate` radians per second. These are the equations of Clohessy and Wiltshire.
    pub fn after(self, rate: f64, time: f64) -> Self {
        let DVec3 { x, y, z } = self.position;
        let DVec3 { x: u, y: v, z: w } = self.velocity / rate;
        let turned = rate * time;
        let (sin, cos) = turned.sin_cos();
        let rest = 1.0 - cos;
        Self {
            position: DVec3::new(
                x - 6.0 * (turned - sin) * y + (4.0 * sin - 3.0 * turned) * u
                    - 2.0 * rest * v,
                (4.0 - 3.0 * cos) * y + 2.0 * rest * u + sin * v,
                z * cos + w * sin,
            ),
            velocity: rate
                * DVec3::new(
                    -6.0 * rest * y + (4.0 * cos - 3.0) * u - 2.0 * sin * v,
                    3.0 * sin * y + 2.0 * sin * u + cos * v,
                    w * cos - z * sin,
                ),
        }
    }
}
// ANCHOR_END: after

// ANCHOR: velocity_to
impl Relative {
    /// The velocity that the ship needs here to be at the `goal` after `time` seconds. A
    /// push to the side has no effect at all after half a revolution or a whole one.
    pub fn velocity_to(self, goal: DVec3, rate: f64, time: f64) -> DVec3 {
        let turned = rate * time;
        let (sin, cos) = turned.sin_cos();
        let still = Self {
            velocity: DVec3::ZERO,
            ..self
        };
        // How far the goal is from the place where the ship would drift without any motion.
        let miss = rate * (goal - still.after(rate, time).position);
        // Two equations with two unknown numbers: forward and up depend on each other.
        let (a, b) = (4.0 * sin - 3.0 * turned, 2.0 * (1.0 - cos));
        let all = a * sin + b * b;
        DVec3::new(
            (sin * miss.x + b * miss.y) / all,
            (a * miss.y - b * miss.x) / all,
            miss.z / sin,
        )
    }
}
// ANCHOR_END: velocity_to

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::Elements;

    const MU: f64 = 3.986e14;
    const RADIUS: f64 = 6.778e6;

    fn circle(radius: f64, angle: f64) -> StateVector {
        let (sin, cos) = angle.sin_cos();
        let speed = (MU / radius).sqrt();
        StateVector {
            position: radius * DVec3::new(cos, 0.0, sin),
            velocity: speed * DVec3::new(-sin, 0.0, cos),
        }
    }

    #[test]
    fn both_are_at_the_place_of_the_burn() {
        let lead = 0.7;
        for revolutions in [1, 5] {
            let phasing = Phasing::new(MU, RADIUS, lead, revolutions);
            let mut ship = circle(RADIUS, 0.0);
            ship.velocity += phasing.burn * DVec3::Z;
            let orbit = Orbit::from_state(ship, MU);
            assert!(
                (orbit.periapsis_distance() / phasing.opposite - 1.0).abs() < 1e-12
            );
            let there = orbit.state_at(phasing.time).position;
            let target = Orbit::from_state(circle(RADIUS, lead), MU);
            let other = target.state_at(phasing.time).position;
            assert!(there.distance(other) < 1.0, "{there} {other}");
        }
    }

    #[test]
    fn orbits_have_the_same_distance_where_they_cross() {
        let orbit = |axis: f64, eccentricity: f64| {
            let elements = Elements {
                semi_major_axis: axis,
                eccentricity,
                inclination: 0.0,
                node: 0.0,
                periapsis: 0.0,
                mean_longitude: 0.0,
            };
            Orbit::new(elements, MU)
        };
        let turn = 1.2;
        let [one, other] = [orbit(7.0e6, 0.1), orbit(7.3e6, 0.05)];
        let angles = crossings(&one, &other, turn).unwrap();
        for angle in angles {
            let [r, s] = [one.radius(angle), other.radius(angle - turn)];
            assert!((r / s - 1.0).abs() < 1e-12, "{r} {s}");
        }
        assert!((angles[0] - angles[1]).abs() > 0.1);
        assert_eq!(crossings(&one, &orbit(9e6, 0.05), turn), None);
        assert_eq!(crossings(&one, &one, 0.0), None);
    }

    #[test]
    fn the_equations_agree_with_two_orbits() {
        // Half a kilometer above, one behind and 200 meters aside, with some motion.
        let target = circle(RADIUS, 0.0);
        let rate = (MU / RADIUS.powi(3)).sqrt();
        let ship = StateVector {
            position: DVec3::new(RADIUS + 500.0, 200.0, -1000.0),
            velocity: target.velocity + DVec3::new(0.3, -0.1, -0.5),
        };
        let start = Relative::new(target, ship);
        let [target, ship] = [target, ship].map(|state| Orbit::from_state(state, MU));
        for part in [0.1, 0.5, 1.0] {
            let time = part * TAU / rate;
            let seen = Relative::new(target.state_at(time), ship.state_at(time));
            let computed = start.after(rate, time);
            let gone = seen.position.distance(start.position);
            let error = seen.position.distance(computed.position);
            assert!(error < 2e-3 * gone, "{part}: {error} of {gone}");
            let error = seen.velocity.distance(computed.velocity);
            assert!(error < 3e-3, "{part}: {error}");
        }
    }

    #[test]
    fn the_velocity_is_the_change_of_the_place() {
        // The target climbs, too: its orbit is not quite a circle.
        let target = circle(RADIUS, 0.4);
        let target = StateVector {
            velocity: 1.003 * target.velocity + 5.0 * target.position.normalize(),
            ..target
        };
        let axes = orbit_axes(target);
        let ship = StateVector {
            position: target.position + axes * DVec3::new(-9e3, 700.0, 300.0),
            velocity: target.velocity + axes * DVec3::new(2.0, -3.0, 1.0),
        };
        let orbits = [target, ship].map(|state| Orbit::from_state(state, MU));
        let seen = |time: f64| {
            let [target, ship] = [0, 1].map(|i| orbits[i].state_at(time));
            Relative::new(target, ship)
        };
        let change = (seen(1.0).position - seen(-1.0).position) / 2.0;
        assert!(change.distance(seen(0.0).velocity) < 1e-4, "{change}");
    }

    #[test]
    fn a_push_arrives_at_the_goal() {
        let rate = 1.13e-3;
        let start = Relative {
            position: DVec3::new(-3000.0, -400.0, 150.0),
            velocity: DVec3::ZERO,
        };
        let goal = DVec3::new(-100.0, 0.0, 0.0);
        for part in [0.1, 0.4, 0.8] {
            let time = part * TAU / rate;
            let velocity = start.velocity_to(goal, rate, time);
            let end = Relative { velocity, ..start }.after(rate, time);
            assert!(end.position.distance(goal) < 1e-8, "{}", end.position);
        }
    }
}
