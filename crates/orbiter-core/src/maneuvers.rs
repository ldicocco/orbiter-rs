//! What it costs to change an orbit, and where to do it.
//!
//! Port of: Src/Orbiter/MfdAlign.cpp, Src/Orbiter/Element.cpp
//!
//! The original computes the nodes inside of the instrument. For changes of size and shape
//! it has nothing.

use std::f64::consts::{PI, TAU};

use glam::DVec3;

use crate::elements::{Elements, Orbit};
use crate::gravity::StateVector;

// ANCHOR: hohmann
/// A flight between two circular orbits along half an ellipse, with a burn at each end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hohmann {
    /// The changes of speed at the start and at the end, in m/s: positive is forward.
    pub burns: [f64; 2],
    /// The time from one burn to the other, in seconds.
    pub time: f64,
}

impl Hohmann {
    /// From a circle with the radius `from` to one with the radius `to`, in meters.
    pub fn new(mu: f64, from: f64, to: f64) -> Self {
        let axis = (from + to) / 2.0;
        let circular = |radius: f64| (mu / radius).sqrt();
        let on_ellipse = |radius: f64| (mu * (2.0 / radius - 1.0 / axis)).sqrt();
        Self {
            burns: [
                on_ellipse(from) - circular(from),
                circular(to) - on_ellipse(to),
            ],
            time: PI * (axis.powi(3) / mu).sqrt(),
        }
    }
}
// ANCHOR_END: hohmann

// ANCHOR: leap
/// A flight that leaves a circle forward and is at a larger distance after some time, on a
/// part of an ellipse or of a hyperbola.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leap {
    /// The speed after the burn, in m/s.
    pub speed: f64,
    /// The angle from the place of the burn to that of the arrival, seen from the center.
    pub angle: f64,
    /// The time from one to the other, in seconds.
    pub time: f64,
}

impl Leap {
    /// From the circle with the radius `from` to the distance `to`, in meters. If the time is
    /// longer than half an ellipse takes, the answer is half an ellipse.
    pub fn new(mu: f64, from: f64, to: f64, time: f64) -> Self {
        let escape = (2.0 * mu / from).sqrt();
        let slowest = escape * (to / (from + to)).sqrt();
        // Who is faster arrives earlier, so halving the interval finds the speed.
        let [mut low, mut high] = [slowest, 10.0 * escape];
        for _ in 0..60 {
            let middle = f64::midpoint(low, high);
            if Self::with_speed(mu, [from, to], middle).time > time {
                low = middle;
            } else {
                high = middle;
            }
        }
        Self::with_speed(mu, [from, to], high)
    }

    fn with_speed(mu: f64, [from, to]: [f64; 2], speed: f64) -> Self {
        let axis = 1.0 / (2.0 / from - speed.powi(2) / mu);
        let elements = Elements {
            semi_major_axis: axis,
            eccentricity: 1.0 - from / axis,
            ..Elements::default()
        };
        let orbit = Orbit::new(elements, mu);
        let cosine = (orbit.semi_latus_rectum / to - 1.0) / elements.eccentricity;
        let angle = cosine.clamp(-1.0, 1.0).acos();
        Self {
            speed,
            angle,
            time: orbit.time_to(angle, 0.0).unwrap_or(f64::INFINITY),
        }
    }
}
// ANCHOR_END: leap

// ANCHOR: escape
/// A burn forward that leaves a body for good, or the same burn backward that catches a ship.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Escape {
    /// The change of speed, in m/s.
    pub burn: f64,
    /// The angle from the place of the burn to the direction in which the ship finally flies,
    /// seen from the center.
    pub angle: f64,
}

impl Escape {
    /// From a circle with this radius, so that the speed `excess` remains far away.
    pub fn new(mu: f64, radius: f64, excess: f64) -> Self {
        let circular = (mu / radius).sqrt();
        // The energy of the escape and that of the remaining speed are simply added.
        let speed = excess.hypot(std::f64::consts::SQRT_2 * circular);
        let eccentricity = 1.0 + radius * excess.powi(2) / mu;
        Self {
            burn: speed - circular,
            angle: (-1.0 / eccentricity).acos(),
        }
    }
}
// ANCHOR_END: escape

// ANCHOR: turn
/// What it costs to turn a velocity by an angle with one sudden push.
pub fn sudden_turn(speed: f64, angle: f64) -> f64 {
    2.0 * speed * (angle / 2.0).sin()
}

/// The same with a push that is always at a right angle to the velocity.
pub fn steady_turn(speed: f64, angle: f64) -> f64 {
    speed * angle
}
// ANCHOR_END: turn

// ANCHOR: node
/// A place where the orbit of a ship goes through another plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    /// The angle from the ship to this place, in the direction of flight, from 0 to 2π.
    pub ahead: f64,
    /// The seconds until the ship is there.
    pub time: f64,
    /// Its speed there, in m/s.
    pub speed: f64,
}

/// How the plane of an orbit lies against another plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossing {
    /// The angle between the planes, from 0 to π.
    pub tilt: f64,
    /// Where the ship comes up through the other plane. There a push toward the antinormal
    /// side makes the angle smaller. An open orbit may never get there.
    pub ascending: Option<Node>,
    /// Where it goes down. There the push goes to the normal side.
    pub descending: Option<Node>,
}

impl Crossing {
    /// The nodes of an orbit on which a ship is `now`, against the plane with this normal.
    /// C++: `Instrument_OPlaneAlign::UpdateDraw`.
    pub fn new(orbit: &Orbit, now: StateVector, other: DVec3) -> Self {
        let own = now.angular_momentum();
        let to_node = own.cross(other).normalize_or_zero();
        // The angle from the ship to the node, along the flight.
        let forward = now.position.cross(own).normalize_or_zero();
        let outward = now.position.normalize_or_zero();
        let ahead = to_node.dot(forward).atan2(to_node.dot(outward));
        let node = |ahead: f64| {
            let anomaly = orbit.true_anomaly_at(0.0) + ahead;
            Some(Node {
                ahead: ahead.rem_euclid(TAU),
                time: orbit.time_to(anomaly, 0.0).filter(|time| *time >= 0.0)?,
                speed: orbit.speed(orbit.radius(anomaly)),
            })
        };
        Self {
            tilt: own.angle_between(other),
            ascending: node(ahead),
            descending: node(ahead + PI),
        }
    }
}
// ANCHOR_END: node

#[cfg(test)]
mod tests {
    use super::*;

    const MU: f64 = 3.986e14;

    /// A circle or an ellipse against the plane of the x and z axes.
    fn orbit(eccentricity: f64) -> Orbit {
        let elements = Elements {
            semi_major_axis: 7e6 / (1.0 - eccentricity),
            eccentricity,
            inclination: 0.3,
            node: 1.0,
            periapsis: 1.4,
            mean_longitude: 1.4,
        };
        Orbit::new(elements, MU)
    }

    #[test]
    fn the_ship_is_in_the_other_plane_at_its_nodes() {
        // The open orbit has only one node, which is before its periapsis, and it is behind
        // the ship in the last case.
        for (eccentricity, now, count) in [
            (0.0, 700.0, 2),
            (0.3, 700.0, 2),
            (1.5, -700.0, 1),
            (1.5, 700.0, 0),
        ] {
            let orbit = orbit(eccentricity);
            // The same orbit with the present as its epoch, as the instrument has it.
            let state = orbit.state_at(now);
            let orbit = Orbit::from_state(state, MU);
            let crossing = Crossing::new(&orbit, state, DVec3::Y);
            assert!((crossing.tilt - 0.3).abs() < 1e-12);
            let nodes = [(crossing.ascending, 1.0), (crossing.descending, -1.0)];
            let mut met = 0;
            for (node, up) in nodes {
                let Some(node) = node else { continue };
                met += 1;
                let there = orbit.state_at(node.time);
                assert!(there.position.y.abs() < 1e-3, "{}", there.position);
                assert!(there.velocity.y * up > 0.0);
                assert!((there.velocity.length() - node.speed).abs() < 1e-6);
                let turned = there.position.angle_between(state.position);
                let ahead = node.ahead.min(TAU - node.ahead);
                assert!((turned - ahead).abs() < 1e-9);
            }
            assert_eq!(met, count);
        }
    }

    #[test]
    fn a_push_at_the_node_turns_the_plane() {
        let orbit = orbit(0.0);
        let state = orbit.state_at(0.0);
        let orbit = Orbit::from_state(state, MU);
        let crossing = Crossing::new(&orbit, state, DVec3::Y);
        let node = crossing.ascending.unwrap();
        let mut there = orbit.state_at(node.time);
        // To the antinormal side and a little back, so that the speed stays.
        let change = sudden_turn(node.speed, crossing.tilt);
        let normal = there.angular_momentum().normalize();
        let ahead = there.velocity.normalize();
        let half = crossing.tilt / 2.0;
        there.velocity -= change * (normal * half.cos() + ahead * half.sin());
        assert!((there.velocity.length() - node.speed).abs() < 1e-6);
        let after = there.angular_momentum().angle_between(DVec3::Y);
        assert!(after < 1e-9, "{after}");
        assert!(change < steady_turn(node.speed, crossing.tilt));
    }

    #[test]
    fn a_transfer_arrives_at_the_other_circle() {
        let flight = Hohmann::new(MU, 7e6, 42e6);
        let start = StateVector {
            position: DVec3::X * 7e6,
            velocity: DVec3::Z * ((MU / 7e6).sqrt() + flight.burns[0]),
        };
        let orbit = Orbit::from_state(start, MU);
        let end = orbit.state_at(flight.time);
        assert!((end.position.x / -42e6 - 1.0).abs() < 1e-12);
        let speed = end.velocity.length() + flight.burns[1];
        assert!((speed / (MU / 42e6).sqrt() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn an_escape_keeps_its_speed_and_its_direction() {
        let radius = 6.8e6;
        let escape = Escape::new(MU, radius, 3_000.0);
        let start = StateVector {
            position: DVec3::X * radius,
            velocity: DVec3::Z * ((MU / radius).sqrt() + escape.burn),
        };
        // After a year the Earth is a point, and the ship still feels a little of it.
        let end = Orbit::from_state(start, MU).state_at(3e7);
        assert!((end.velocity.length() - 3_000.0).abs() < 2.0);
        let (sin, cos) = escape.angle.sin_cos();
        let direction = DVec3::new(cos, 0.0, sin);
        assert!(end.velocity.angle_between(direction) < 1e-3);
    }

    #[test]
    fn a_leap_is_there_in_time() {
        let [from, to] = [6.7e6, 3.8e8];
        let half = Hohmann::new(MU, from, to).time;
        // The last one is faster than the speed of escape.
        for part in [2.0, 0.99, 0.7, 0.4, 0.2] {
            let leap = Leap::new(MU, from, to, part * half);
            assert!((leap.time / half - part.min(1.0)).abs() < 1e-6, "{leap:?}");
            let start = StateVector {
                position: DVec3::X * from,
                velocity: DVec3::Z * leap.speed,
            };
            let end = Orbit::from_state(start, MU).state_at(leap.time);
            assert!((end.position.length() / to - 1.0).abs() < 1e-6);
            let angle = end.position.z.atan2(end.position.x).rem_euclid(TAU);
            assert!((angle - leap.angle).abs() < 1e-6);
        }
    }
}
