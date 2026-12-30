//! An orbit as six numbers, and the way from a state to an orbit and back.
//!
//! Port of: Src/Orbiter/Element.cpp, Src/Orbiter/Element.h
//! Not ported: the values that change with time (`Update`), which are results here and
//!   not fields; reading elements from a file, which is in `system.rs`; `PlaneCoeffs`,
//!   which is the angular momentum

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use glam::DVec3;

use crate::gravity::StateVector;
use crate::kepler::{
    eccentric_from_mean, eccentric_from_true, mean_from_eccentric, true_from_eccentric,
};

/// Below this eccentricity an orbit is a circle, and its lowest point is a convention.
const CIRCLE: f64 = 1e-8;
/// Below this inclination an orbit lies in the reference plane, and its node is a
/// convention.
const LEVEL: f64 = 1e-8;

// ANCHOR: elements
/// The six numbers, in the order and with the meaning of a scenario file.
///
/// All angles are in radians. The reference plane is that of the x and z axes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Elements {
    /// The semi-major axis a, in meters; negative for an open orbit.
    pub semi_major_axis: f64,
    /// The eccentricity e.
    pub eccentricity: f64,
    /// The inclination i.
    pub inclination: f64,
    /// The longitude of the ascending node, Ω. C++: `theta`.
    pub node: f64,
    /// The longitude of the periapsis, ϖ = Ω + ω. C++: `omegab`.
    pub periapsis: f64,
    /// The mean longitude at the epoch, L = ϖ + M.
    pub mean_longitude: f64,
}
// ANCHOR_END: elements

// ANCHOR: orbit
/// An orbit around a body with a known pull, ready to be asked for places and times.
///
/// Times are in seconds since the epoch of the elements. C++: `Elements` after `Setup`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Orbit {
    /// The six numbers.
    pub elements: Elements,
    /// The gravitational parameter, in m³/s².
    pub mu: f64,
    /// The distance at a right angle to the periapsis, in meters: p = h²/μ.
    pub semi_latus_rectum: f64,
    /// The rate of the mean anomaly n, in radians per second.
    pub mean_motion: f64,
    /// The direction from the center to the periapsis.
    toward_periapsis: DVec3,
    /// The direction of flight at the periapsis.
    ahead: DVec3,
}
// ANCHOR_END: orbit

// ANCHOR: new
impl Orbit {
    /// The orbit with these elements around a body with the gravitational parameter `mu`.
    pub fn new(elements: Elements, mu: f64) -> Self {
        let Elements {
            semi_major_axis: a,
            eccentricity: e,
            inclination,
            node,
            periapsis,
            ..
        } = elements;
        let (sin_i, cos_i) = inclination.sin_cos();
        let (sin_node, cos_node) = node.sin_cos();
        let (sin_arg, cos_arg) = (periapsis - node).sin_cos();
        // Two directions in the plane of the orbit: to the node, and a quarter turn on.
        let to_node = DVec3::new(cos_node, 0.0, sin_node);
        let quarter = DVec3::new(-sin_node * cos_i, sin_i, cos_node * cos_i);
        Self {
            elements,
            mu,
            semi_latus_rectum: a * (1.0 - e * e),
            mean_motion: (mu / (a * a * a).abs()).sqrt(),
            toward_periapsis: to_node * cos_arg + quarter * sin_arg,
            ahead: quarter * cos_arg - to_node * sin_arg,
        }
    }
}
// ANCHOR_END: new

// ANCHOR: state
impl Orbit {
    /// Where the ship is and how it moves, `time` seconds after the epoch.
    /// C++: `Elements::PosVel`.
    pub fn state_at(&self, time: f64) -> StateVector {
        self.state_at_true_anomaly(self.true_anomaly_at(time))
    }

    /// The state at an angle from the periapsis. C++: `Elements::PosVel_TA`.
    pub fn state_at_true_anomaly(&self, angle: f64) -> StateVector {
        let (sin, cos) = angle.sin_cos();
        let e = self.elements.eccentricity;
        let speed = (self.mu / self.semi_latus_rectum).sqrt();
        StateVector {
            position: (self.toward_periapsis * cos + self.ahead * sin)
                * self.radius(angle),
            velocity: (self.ahead * (e + cos) - self.toward_periapsis * sin) * speed,
        }
    }

    /// The angle from the periapsis `time` seconds after the epoch, by way of Kepler's
    /// equation. C++: `Elements::RelPos`.
    pub fn true_anomaly_at(&self, time: f64) -> f64 {
        let e = self.elements.eccentricity;
        let mean = self.mean_anomaly_at(time);
        if e < CIRCLE {
            mean
        } else {
            true_from_eccentric(eccentric_from_mean(mean, e, None), e)
        }
    }

    /// The mean anomaly `time` seconds after the epoch; between 0 and 2π if the orbit is
    /// closed.
    pub fn mean_anomaly_at(&self, time: f64) -> f64 {
        let Elements {
            periapsis,
            mean_longitude,
            ..
        } = self.elements;
        let mean = mean_longitude - periapsis + self.mean_motion * time;
        if self.is_closed() {
            mean.rem_euclid(TAU)
        } else {
            mean
        }
    }
}
// ANCHOR_END: state

// ANCHOR: from
impl Orbit {
    /// The orbit on which a ship with this state is, with the present as its epoch.
    /// C++: `Elements::Calculate`.
    // DIVERGES: the original takes angles from arc cosines, which lose half of their
    // digits near 0 and 180 degrees. These are arc tangents.
    pub fn from_state(state: StateVector, mu: f64) -> Self {
        let StateVector { position, velocity } = state;
        let momentum = state.angular_momentum();
        let mut lowest = state.eccentricity(mu);
        let e = lowest.length();
        let a = -mu / (2.0 * state.energy(mu));

        // The node. An orbit in the reference plane has none: then the x axis stands in.
        let tilt = momentum.x.hypot(momentum.z);
        let inclination = tilt.atan2(momentum.y);
        let to_node = if (LEVEL..PI - LEVEL).contains(&inclination) {
            DVec3::new(-momentum.z, 0.0, momentum.x) / tilt
        } else {
            DVec3::X
        };
        // The periapsis. A circle has none: then the node stands in.
        if e <= CIRCLE {
            lowest = to_node;
        }
        // An angle in the plane of the orbit, from the direction `from` along the flight.
        let angle = |from: DVec3, to: DVec3| {
            let ahead = from.cross(momentum).normalize() * from.length();
            to.dot(ahead).atan2(to.dot(from)).rem_euclid(TAU)
        };
        let node = to_node.z.atan2(to_node.x).rem_euclid(TAU);
        let periapsis = (node + angle(to_node, lowest)).rem_euclid(TAU);
        let true_anomaly = angle(lowest, position);

        let mean = if e <= CIRCLE {
            true_anomaly
        } else if e < 1.0 {
            // The way by the true anomaly divides by a small number near the apoapsis.
            let sine = position.dot(velocity) / (mu * a).sqrt();
            sine.atan2(1.0 - position.length() / a) - sine
        } else {
            let signed = (true_anomaly + PI).rem_euclid(TAU) - PI;
            mean_from_eccentric(eccentric_from_true(signed, e), e)
        };
        let elements = Elements {
            semi_major_axis: a,
            eccentricity: e,
            inclination,
            node,
            periapsis,
            mean_longitude: periapsis + mean,
        };
        Self::new(elements, mu)
    }
}
// ANCHOR_END: from

// ANCHOR: derived
impl Orbit {
    /// Whether the ship comes back.
    pub fn is_closed(&self) -> bool {
        self.elements.eccentricity < 1.0
    }

    /// The distance from the center at an angle from the periapsis. C++: `Rdist`.
    pub fn radius(&self, true_anomaly: f64) -> f64 {
        self.semi_latus_rectum / (1.0 + self.elements.eccentricity * true_anomaly.cos())
    }

    /// The speed at a distance from the center, by the vis-viva equation. C++: `Vmag`.
    pub fn speed(&self, radius: f64) -> f64 {
        (self.mu * (2.0 / radius - 1.0 / self.elements.semi_major_axis)).sqrt()
    }

    /// The smallest distance from the center. C++: `PeDist`.
    pub fn periapsis_distance(&self) -> f64 {
        self.elements.semi_major_axis * (1.0 - self.elements.eccentricity)
    }

    /// The largest distance from the center, if there is one. C++: `ApDist`.
    pub fn apoapsis_distance(&self) -> Option<f64> {
        let Elements {
            semi_major_axis,
            eccentricity,
            ..
        } = self.elements;
        self.is_closed()
            .then_some(semi_major_axis * (1.0 + eccentricity))
    }

    /// The time for a revolution, if there is one. C++: `OrbitT`.
    pub fn period(&self) -> Option<f64> {
        self.is_closed().then_some(TAU / self.mean_motion)
    }

    /// The seconds from `time` to the next passage of the periapsis; negative if an open
    /// orbit has passed it. C++: `PeT`.
    pub fn time_to_periapsis(&self, time: f64) -> f64 {
        self.period().unwrap_or(0.0) - self.mean_anomaly_at(time) / self.mean_motion
    }

    /// The seconds from `time` to the next passage of the apoapsis. C++: `ApT`.
    pub fn time_to_apoapsis(&self, time: f64) -> Option<f64> {
        let period = self.period()?;
        Some((self.time_to_periapsis(time) - period / 2.0).rem_euclid(period))
    }
}
// ANCHOR_END: derived

// ANCHOR: time_to
impl Orbit {
    /// The seconds from `time` until the ship is at an angle from the periapsis. On an open
    /// orbit it can have been there already, and there are angles that it never reaches.
    pub fn time_to(&self, true_anomaly: f64, time: f64) -> Option<f64> {
        let e = self.elements.eccentricity;
        let signed = (true_anomaly + PI).rem_euclid(TAU) - PI;
        let is_reached = self.radius(signed) > 0.0;
        let mean = if e < CIRCLE {
            signed
        } else {
            mean_from_eccentric(eccentric_from_true(signed, e), e)
        };
        let wait = mean - self.mean_anomaly_at(time);
        let wait = if self.is_closed() {
            wait.rem_euclid(TAU)
        } else {
            wait
        };
        is_reached.then_some(wait / self.mean_motion)
    }
}
// ANCHOR_END: time_to

// ANCHOR: anomaly_toward
impl Orbit {
    /// The angle from the periapsis to the place that lies in this direction, seen from the
    /// center. The direction may point a little out of the plane.
    pub fn anomaly_toward(&self, direction: DVec3) -> f64 {
        let [along, across] = [0.0, FRAC_PI_2]
            .map(|angle| self.state_at_true_anomaly(angle).position.normalize());
        direction.dot(across).atan2(direction.dot(along))
    }
}
// ANCHOR_END: anomaly_toward

#[cfg(test)]
mod tests {
    use orbiter_golden::{Value, assert_close, cases, number, numbers, section};

    use super::*;

    /// The seconds after J2000 are the simulation times of the oracle.
    fn orbit(case: &Value) -> Orbit {
        let [a, e, i, node, periapsis, mean_longitude] =
            ["a", "e", "i", "theta", "omegab", "L"].map(|key| number(&case[key]));
        let mu = 6.67259e-11 * (number(&case["M"]) + number(&case["m"]));
        let elements = Elements {
            semi_major_axis: a,
            eccentricity: e,
            inclination: i,
            node,
            periapsis,
            mean_longitude,
        };
        Orbit::new(elements, mu)
    }

    #[track_caller]
    fn assert_near(ours: DVec3, golden: &Value, tolerance: f64) {
        let golden = DVec3::from(numbers::<3>(golden));
        let error = ours.distance(golden) / golden.length();
        assert!(error <= tolerance, "{ours} is not {golden}: {error:e}");
    }

    #[test]
    fn places_and_speeds_are_the_originals() {
        for case in cases(&section("math", "element")) {
            let orbit = orbit(case);
            assert_close(orbit.semi_latus_rectum, number(&case["p"]), 1e-15);
            assert_close(orbit.periapsis_distance(), number(&case["pedist"]), 1e-15);
            if let (Some(highest), Some(period)) =
                (orbit.apoapsis_distance(), orbit.period())
            {
                assert_close(highest, number(&case["apdist"]), 1e-15);
                assert_close(period, number(&case["orbitT"]), 1e-15);
            }
            for moment in cases(&case["posvel"]) {
                let state = orbit.state_at(number(&moment["t"]));
                assert_near(state.position, &moment["pos"], 1e-13);
                assert_near(state.velocity, &moment["vel"], 1e-13);
            }
        }
    }

    #[test]
    fn elements_of_a_state_are_the_originals() {
        for case in cases(&section("math", "calculate")) {
            let state = StateVector {
                position: numbers(&case["R"]).into(),
                velocity: numbers(&case["V"]).into(),
            };
            let orbit = Orbit::from_state(state, number(&case["mu"]));
            let elements = orbit.elements;
            for (ours, key) in [
                (elements.semi_major_axis, "a"),
                (elements.eccentricity, "e"),
                (elements.inclination, "i"),
                (elements.node, "theta"),
                (elements.periapsis, "omegab"),
                (orbit.semi_latus_rectum, "p"),
                (orbit.periapsis_distance(), "pedist"),
            ] {
                assert_close(ours, number(&case[key]), 5e-14);
            }
            // The original's mean longitude is that of its epoch, `simt` seconds ago.
            let ago = number(&case["simt"]);
            let then = elements.mean_longitude - orbit.mean_motion * ago;
            let turns = (then - number(&case["L"])) / TAU;
            assert!((turns - turns.round()).abs() < 1e-14, "{turns}");
            if let Some(period) = orbit.period() {
                assert_close(period, number(&case["orbitT"]), 1e-14);
                let [peri, apo] = ["peT", "apT"].map(|key| number(&case[key]));
                assert_close(orbit.time_to_periapsis(0.0), peri, 1e-12);
                assert_close(orbit.time_to_apoapsis(0.0).unwrap(), apo, 1e-12);
            }
        }
    }

    /// All the shapes and places, the special ones too, on which a sign can go wrong.
    #[test]
    fn a_state_survives_the_way_to_the_elements_and_back() {
        let mu = 3.986e14;
        for eccentricity in [0.0, 1e-9, 1e-4, 0.3, 0.97, 1.02, 3.0] {
            for inclination in [0.0, 1e-9, 1e-5, 0.9, 2.4, PI] {
                for mean_longitude in [0.1, 2.0, 4.0, 6.2] {
                    let size = if eccentricity < 1.0 { 1e7 } else { -1e7 };
                    let elements = Elements {
                        semi_major_axis: size,
                        eccentricity,
                        inclination,
                        node: 1.0,
                        periapsis: 3.0,
                        mean_longitude,
                    };
                    let state = Orbit::new(elements, mu).state_at(500.0);
                    let back = Orbit::from_state(state, mu).state_at(0.0);
                    let error = state.position.distance(back.position)
                        / state.position.length();
                    // Below the two limits the conventions cost up to 1e-8.
                    let limit = if inclination == 1e-9 || eccentricity == 1e-9 {
                        2e-8
                    } else {
                        1e-10
                    };
                    assert!(error < limit, "{elements:?}: {error:e}");
                }
            }
        }
    }

    #[test]
    fn the_two_formulas_for_the_speed_agree() {
        let elements = Elements {
            semi_major_axis: 2e7,
            eccentricity: 0.6,
            ..Elements::default()
        };
        let orbit = Orbit::new(elements, 3.986e14);
        for angle in [0.0, 1.0, 2.0, 3.0] {
            let state = orbit.state_at_true_anomaly(angle);
            let speed = orbit.speed(state.position.length());
            assert_close(state.velocity.length(), speed, 1e-14);
        }
    }
}
