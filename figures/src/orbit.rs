//! What the figures need to know about orbits, in the plane of the drawing.
//!
//! Lengths and times are in the figure's units. The physics comes from `orbiter-core`.

use std::f64::consts::TAU;

use orbiter_core::elements::Orbit;
use orbiter_core::glam::{DVec2, DVec3};
use orbiter_core::gravity::{StateVector, pull};
use orbiter_core::integrators::{Method, falling};
use orbiter_core::kepler::eccentric_from_mean;

use crate::canvas::{steps, unit, v};

/// An ellipse in its own plane, with the center of attraction at the origin and the
/// periapsis on the positive x axis.
#[derive(Clone, Copy, Debug)]
pub struct Ellipse {
    pub a: f64,
    pub e: f64,
}

impl Ellipse {
    /// The orbit with these distances at its lowest and highest points.
    pub fn between(periapsis: f64, apoapsis: f64) -> Self {
        Self {
            a: (periapsis + apoapsis) / 2.0,
            e: (apoapsis - periapsis) / (apoapsis + periapsis),
        }
    }

    pub fn b(&self) -> f64 {
        self.a * (1.0 - self.e * self.e).sqrt()
    }

    /// The distance at a true anomaly.
    pub fn radius(&self, true_anomaly: f64) -> f64 {
        self.a * (1.0 - self.e * self.e) / (1.0 + self.e * true_anomaly.cos())
    }

    pub fn at_true(&self, true_anomaly: f64) -> DVec2 {
        unit(true_anomaly) * self.radius(true_anomaly)
    }

    pub fn at_eccentric(&self, eccentric: f64) -> DVec2 {
        v(
            self.a * (eccentric.cos() - self.e),
            self.b() * eccentric.sin(),
        )
    }

    pub fn at_mean(&self, mean: f64) -> DVec2 {
        self.at_eccentric(eccentric_anomaly(mean, self.e))
    }

    /// The direction of flight at a true anomaly.
    pub fn heading(&self, true_anomaly: f64) -> DVec2 {
        v(-true_anomaly.sin(), self.e + true_anomaly.cos()).normalize()
    }

    /// The closed curve.
    pub fn points(&self) -> impl Iterator<Item = DVec2> {
        let ellipse = *self;
        steps(0.0, TAU, 180).map(move |angle| ellipse.at_eccentric(angle))
    }
}

/// The solution of Kepler's equation for a closed orbit.
pub fn eccentric_anomaly(mean: f64, e: f64) -> f64 {
    eccentric_from_mean(mean, e, None)
}

/// The path of a body around the origin with μ = 1, as pairs of position and velocity.
pub fn fall(
    position: DVec2,
    velocity: DVec2,
    step: f64,
) -> impl Iterator<Item = [DVec2; 2]> {
    let rate = falling(|_, position| pull(-position, 1.0));
    let start = StateVector {
        position: position.extend(0.0),
        velocity: velocity.extend(0.0),
    };
    std::iter::successors(Some(start), move |&state| {
        Some(Method::Rk4.step(state, step, &rate))
    })
    .map(|state| [state.position.truncate(), state.velocity.truncate()])
}

/// The path from `state` with μ = 1 until it is `distance` away or, on a closed orbit, back
/// again.
pub fn path(state: StateVector, distance: f64) -> Vec<DVec2> {
    let orbit = Orbit::from_state(state, 1.0);
    let start = orbit.true_anomaly_at(0.0);
    steps(0.0, TAU, 720)
        .map(|angle| {
            orbit
                .state_at_true_anomaly(start + angle)
                .position
                .truncate()
        })
        .take_while(|position| position.length() < distance)
        .collect()
}

/// A parallel projection of space for drawings, with z upward and right-handed axes, as in
/// textbooks. (The simulator's frames are left-handed; Volume 1, Appendix C.)
#[derive(Clone, Copy, Debug)]
pub struct Projection {
    /// The direction the viewer looks from, as angles in radians.
    pub azimuth: f64,
    pub elevation: f64,
}

impl Projection {
    pub fn place(&self, point: DVec3) -> DVec2 {
        let (sin_a, cos_a) = self.azimuth.sin_cos();
        let (sin_e, cos_e) = self.elevation.sin_cos();
        let toward = point.x * cos_a + point.y * sin_a;
        v(
            -point.x * sin_a + point.y * cos_a,
            point.z * cos_e - toward * sin_e,
        )
    }

    /// How near the point is to the viewer; negative behind the plane of the drawing.
    pub fn depth(&self, point: DVec3) -> f64 {
        let (sin_a, cos_a) = self.azimuth.sin_cos();
        let (sin_e, cos_e) = self.elevation.sin_cos();
        (point.x * cos_a + point.y * sin_a) * cos_e + point.z * sin_e
    }
}
