//! The flight whose numbers the screens of this part show.
//!
//! It is the rendezvous of the original's tutorial "DG-ISS Sync Dock": a Delta-glider in
//! the same plane as the International Space Station and a few degrees ahead of it.
//! Everything else on the screens is computed from these two states.
//!
//! Vectors are right-handed here, with x toward the spring equinox and z toward the
//! ecliptic's north, as in textbooks.

use std::f64::consts::{PI, TAU};

use orbiter_core::bodies::{self, Body};
use orbiter_core::glam::{DMat3, DVec2, DVec3};

use crate::canvas::v;
use crate::orbit::eccentric_anomaly;

/// The date of the scenario, a Modified Julian Date.
pub const DATE: f64 = 51_982.029_365_012_7;

pub fn earth() -> &'static Body {
    bodies::find("Earth").expect("the catalogue has the Earth")
}

#[derive(Clone, Copy, Debug)]
pub struct State {
    pub position: DVec3,
    pub velocity: DVec3,
}

impl State {
    /// The unit vector along the orbital angular momentum: "orbit-normal".
    pub fn normal(&self) -> DVec3 {
        self.position.cross(self.velocity).normalize()
    }

    /// The same orbit in a plane turned around `axis`.
    pub fn turned(&self, axis: DVec3, angle: f64) -> Self {
        let turn = DMat3::from_axis_angle(axis, angle);
        Self {
            position: turn * self.position,
            velocity: turn * self.velocity,
        }
    }
}

/// The ship, GL-02.
pub fn ship() -> State {
    State {
        position: DVec3::new(3_182_006.93, -2_158_179.00, 5_462_946.81),
        velocity: DVec3::new(6_684.585, -183.348, -3_940.132),
    }
}

/// The station.
pub fn station() -> State {
    State {
        position: DVec3::new(2_356_694.58, -2_131_257.49, 5_933_427.42),
        velocity: DVec3::new(7_069.496, -522.751, -3_001.303),
    }
}

/// The six elements of an orbit around the Earth, closed or open.
#[derive(Clone, Copy, Debug)]
pub struct Elements {
    pub mu: f64,
    pub a: f64,
    pub e: f64,
    pub inclination: f64,
    /// The longitude of the ascending node.
    pub node: f64,
    /// The angle from the node to the periapsis.
    pub periapsis: f64,
    pub true_anomaly: f64,
}

impl From<State> for Elements {
    fn from(state: State) -> Self {
        Self::around(earth().mu(), state)
    }
}

impl Elements {
    /// The orbit of a state around a body, given by its gravitational parameter.
    pub fn around(mu: f64, State { position, velocity }: State) -> Self {
        let r = position.length();
        let h = position.cross(velocity);
        let to_node = DVec3::Z.cross(h).normalize();
        let to_periapsis = velocity.cross(h) / mu - position / r;
        let angle = |from: DVec3, to: DVec3| {
            let (x, y) = (from.dot(to), from.cross(to).dot(h.normalize()));
            y.atan2(x).rem_euclid(TAU)
        };
        Self {
            mu,
            a: 1.0 / (2.0 / r - velocity.length_squared() / mu),
            e: to_periapsis.length(),
            inclination: (h.z / h.length()).acos(),
            node: to_node.y.atan2(to_node.x).rem_euclid(TAU),
            periapsis: angle(to_node, to_periapsis),
            true_anomaly: angle(to_periapsis, position),
        }
    }

    pub fn is_closed(&self) -> bool {
        self.e < 1.0
    }

    pub fn b(&self) -> f64 {
        self.a.abs() * (1.0 - self.e * self.e).abs().sqrt()
    }

    pub fn lowest(&self) -> f64 {
        self.a * (1.0 - self.e)
    }

    pub fn highest(&self) -> f64 {
        self.a * (1.0 + self.e)
    }

    pub fn radius(&self) -> f64 {
        self.radius_at(self.true_anomaly)
    }

    pub fn radius_at(&self, true_anomaly: f64) -> f64 {
        self.a * (1.0 - self.e * self.e) / (1.0 + self.e * true_anomaly.cos())
    }

    pub fn speed(&self) -> f64 {
        self.speed_at(self.true_anomaly)
    }

    pub fn speed_at(&self, true_anomaly: f64) -> f64 {
        (self.mu * (2.0 / self.radius_at(true_anomaly) - 1.0 / self.a)).sqrt()
    }

    /// Seconds per radian of mean anomaly.
    fn pace(&self) -> f64 {
        (self.a.abs().powi(3) / self.mu).sqrt()
    }

    pub fn period(&self) -> f64 {
        TAU * self.pace()
    }

    /// The mean anomaly at a true anomaly: from 0 to 2π on an ellipse, negative before the
    /// periapsis of a hyperbola.
    pub fn mean_at(&self, true_anomaly: f64) -> f64 {
        let ratio = ((1.0 - self.e) / (1.0 + self.e)).abs().sqrt();
        let half = ratio * (true_anomaly / 2.0).tan();
        if self.is_closed() {
            let eccentric = 2.0 * half.atan();
            (eccentric - self.e * eccentric.sin()).rem_euclid(TAU)
        } else {
            let hyperbolic = 2.0 * half.atanh();
            self.e * hyperbolic.sinh() - hyperbolic
        }
    }

    pub fn mean_anomaly(&self) -> f64 {
        self.mean_at(self.true_anomaly)
    }

    /// The seconds until a closed orbit passes a true anomaly the next time.
    pub fn time_to(&self, true_anomaly: f64) -> f64 {
        let ahead = self.mean_at(true_anomaly) - self.mean_anomaly();
        ahead.rem_euclid(TAU) * self.pace()
    }

    /// The time to the periapsis; on an open orbit negative once it has been passed.
    pub fn time_to_lowest(&self) -> f64 {
        if self.is_closed() {
            self.time_to(0.0)
        } else {
            -self.mean_anomaly() * self.pace()
        }
    }

    pub fn time_to_highest(&self) -> f64 {
        self.time_to(PI)
    }

    pub fn longitude_of_periapsis(&self) -> f64 {
        (self.node + self.periapsis).rem_euclid(TAU)
    }

    pub fn true_longitude(&self) -> f64 {
        (self.longitude_of_periapsis() + self.true_anomaly).rem_euclid(TAU)
    }

    pub fn mean_longitude(&self) -> f64 {
        (self.longitude_of_periapsis() + self.mean_anomaly()).rem_euclid(TAU)
    }

    /// The position and the velocity at the true anomaly.
    pub fn state(&self) -> State {
        let from_node = self.periapsis + self.true_anomaly;
        let pace = (self.mu / (self.a * (1.0 - self.e * self.e))).sqrt();
        let (sin, cos) = self.true_anomaly.sin_cos();
        let [out, along] = [from_node, from_node + PI / 2.0].map(|a| self.direction(a));
        State {
            position: self.position(),
            velocity: (out * self.e * sin + along * (1.0 + self.e * cos)) * pace,
        }
    }

    /// The closed orbit some seconds later.
    pub fn later(&self, seconds: f64) -> Self {
        let mean = (self.mean_anomaly() + seconds / self.pace()).rem_euclid(TAU);
        let half = (eccentric_anomaly(mean, self.e) / 2.0).tan();
        let ratio = ((1.0 + self.e) / (1.0 - self.e)).sqrt();
        Self {
            true_anomaly: (2.0 * (ratio * half).atan()).rem_euclid(TAU),
            ..*self
        }
    }

    /// The position in space at a true anomaly.
    pub fn position_at(&self, true_anomaly: f64) -> DVec3 {
        self.direction(self.periapsis + true_anomaly) * self.radius_at(true_anomaly)
    }

    /// The unit vector in the orbital plane at an angle from the ascending node.
    pub fn direction(&self, from_node: f64) -> DVec3 {
        let turn = DMat3::from_rotation_z(self.node)
            * DMat3::from_rotation_x(self.inclination);
        turn * DVec3::new(from_node.cos(), from_node.sin(), 0.0)
    }

    pub fn position(&self) -> DVec3 {
        self.position_at(self.true_anomaly)
    }

    pub fn normal(&self) -> DVec3 {
        self.direction(0.0).cross(self.direction(PI / 2.0))
    }
}

/// The plane on which an instrument projects orbits.
#[derive(Clone, Copy, Debug)]
pub struct Plane {
    right: DVec3,
    up: DVec3,
}

impl Plane {
    /// The plane of the reference frame, seen from the north.
    pub const FRAME: Self = Self {
        right: DVec3::X,
        up: DVec3::Y,
    };

    /// The plane of an orbit, turned back so that a point's angle on the screen is its true
    /// longitude.
    pub fn of(orbit: &Elements) -> Self {
        let turn = DMat3::from_rotation_z(orbit.node)
            * DMat3::from_rotation_x(orbit.inclination)
            * DMat3::from_rotation_z(-orbit.node);
        Self {
            right: turn * DVec3::X,
            up: turn * DVec3::Y,
        }
    }

    pub fn place(&self, point: DVec3) -> DVec2 {
        v(point.dot(self.right), point.dot(self.up))
    }
}

/// Longitude and latitude, in radians, of the point below a position `seconds` after the
/// date of the scenario. The two angles of the Earth's rotation are the original's.
pub fn below(position: DVec3, seconds: f64) -> DVec2 {
    const OBLIQUITY: f64 = 0.409_092_802_3;
    const ANGLE_AT_J2000: f64 = 4.889_487_54;
    let elapsed = (DATE - orbiter_core::constants::MJD_J2000)
        * orbiter_core::constants::DAY
        + seconds;
    let turned = ANGLE_AT_J2000 + TAU * elapsed / earth().rotation;
    let equatorial =
        DMat3::from_rotation_z(-turned) * DMat3::from_rotation_x(OBLIQUITY) * position;
    v(
        equatorial.y.atan2(equatorial.x),
        (equatorial.z / equatorial.length()).asin(),
    )
}
