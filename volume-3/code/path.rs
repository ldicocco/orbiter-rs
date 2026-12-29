//! Simple flights through the air: a ship as a point above an Earth that does not turn.

use orbiter_core::glam::DVec2;

use orbiter_core::atmosphere::US_STANDARD_1976;

/// Gravity on the ground, in meters per second squared.
pub const GRAVITY: f64 = 9.806_65;
/// The radius of the Earth, in meters.
pub const RADIUS: f64 = 6.371_01e6;

/// One step of the fourth-order method of Runge and Kutta.
pub fn runge_kutta<const N: usize>(
    state: [f64; N],
    step: f64,
    rate: impl Fn([f64; N]) -> [f64; N],
) -> [f64; N] {
    let add = |slope: [f64; N], h: f64| {
        std::array::from_fn(|i| f64::mul_add(slope[i], h, state[i]))
    };
    let k1 = rate(state);
    let k2 = rate(add(k1, step / 2.0));
    let k3 = rate(add(k2, step / 2.0));
    let k4 = rate(add(k3, step));
    let slope = |i: usize| (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]) / 6.0;
    add(std::array::from_fn(slope), step)
}

/// The Earth's gravity at an altitude in meters.
pub fn gravity(altitude: f64) -> f64 {
    GRAVITY * (RADIUS / (RADIUS + altitude)).powi(2)
}

/// The density of the air of the Earth: the standard atmosphere, continued thinly.
pub fn density(altitude: f64) -> f64 {
    const TOP: f64 = 86_000.0;
    let thinner = ((altitude - TOP).max(0.0) / -5_800.0).exp();
    US_STANDARD_1976.at(altitude.min(TOP)).density * thinner
}

/// A ship as a point above an Earth that does not turn.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    /// In seconds.
    pub time: f64,
    /// In meters.
    pub altitude: f64,
    /// Along the ground, in meters.
    pub distance: f64,
    /// In m/s.
    pub speed: f64,
    /// The angle of the path above the horizon, in radians.
    pub angle: f64,
}

impl Flight {
    /// At the edge of the air, going down at an angle in degrees.
    pub fn entry(speed: f64, degrees: f64) -> Self {
        Self {
            time: 0.0,
            altitude: 120_000.0,
            distance: 0.0,
            speed,
            angle: -degrees.to_radians(),
        }
    }

    /// ½ϱv², in pascals.
    pub fn dynamic_pressure(&self) -> f64 {
        0.5 * density(self.altitude) * self.speed * self.speed
    }

    /// The flight under gravity and `push`: accelerations along and across the path.
    pub fn fly(
        self,
        step: f64,
        push: impl Fn(&Self) -> DVec2,
    ) -> impl Iterator<Item = Self> {
        std::iter::successors(Some(self), move |now| {
            let time = now.time;
            let flight = |[altitude, distance, speed, angle]: [f64; 4]| Self {
                time,
                altitude,
                distance,
                speed,
                angle,
            };
            let rate = |state: [f64; 4]| {
                let at = flight(state);
                let push = push(&at);
                let (sine, cosine) = at.angle.sin_cos();
                let radius = RADIUS + at.altitude;
                let weight = gravity(at.altitude);
                [
                    at.speed * sine,
                    at.speed * cosine * RADIUS / radius,
                    push.x - weight * sine,
                    push.y / at.speed
                        + (at.speed / radius - weight / at.speed) * cosine,
                ]
            };
            let state = [now.altitude, now.distance, now.speed, now.angle];
            Some(Self {
                time: time + step,
                ..flight(runge_kutta(state, step, rate))
            })
        })
    }
}
