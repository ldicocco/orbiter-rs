//! The flights of Chapters 21 to 25, computed.
//!
//! The manual quotes times, speeds and amounts of fuel. They come from here: point masses
//! in a plane, with the Delta-glider's real masses, thrust and lift, integrated with small
//! steps. The tests of this folder compare them with what the text says. The climb and the
//! way to the Moon follow a flight that was recorded in the original (`Flights/DG to the
//! moon`).
//!
//! What it leaves out: the time to turn the ship, wind, the bulge of the Earth, and what a
//! pilot does wrong. The climb and the way home are logs of the simulator.

use orbiter_core::bodies::{Body, find};
use orbiter_core::glam::DVec2;

use crate::canvas::v;

pub fn earth() -> &'static Body {
    find("Earth").expect("the catalogue has the Earth")
}

pub fn moon() -> &'static Body {
    find("Moon").expect("the catalogue has the Moon")
}

/// The mean distance of the Moon, in meters.
pub fn moon_distance() -> f64 {
    moon().orbit.expect("the Moon has an orbit").semi_major_axis
}

/// The Delta-glider: `DeltaGlider.h`.
pub mod glider {
    /// Both main engines, in vacuum, in newtons ("complex flight model").
    pub const THRUST: f64 = 3.2e5;
    /// The exhaust speed in vacuum, in m/s. The original calls it the specific impulse.
    pub const EXHAUST: f64 = 4e4;
    pub const MAIN_TANK: f64 = 12_900.0;
    /// Empty ship, four people and a full tank for the attitude thrusters, in kilograms.
    pub const DRY: f64 = 11_000.0 + 4.0 * 85.0 + 600.0;
    pub const FULL: f64 = DRY + MAIN_TANK;

    /// The speed change that a mass of fuel gives a ship of mass `mass`, in m/s.
    #[cfg(test)]
    pub fn delta_v(mass: f64, fuel: f64) -> f64 {
        EXHAUST * (mass / (mass - fuel)).ln()
    }

    /// The fuel for a change of speed, in kilograms.
    pub fn fuel(mass: f64, delta_v: f64) -> f64 {
        mass * (1.0 - (-delta_v / EXHAUST).exp())
    }

    /// The length of a burn at full thrust, in seconds.
    pub fn burn(mass: f64, delta_v: f64) -> f64 {
        fuel(mass, delta_v) * EXHAUST / THRUST
    }
}

/// One step of the method of Runge and Kutta.
pub fn runge_kutta<const N: usize>(
    state: [f64; N],
    step: f64,
    rate: impl Fn([f64; N]) -> [f64; N],
) -> [f64; N] {
    let add = |k: [f64; N], h: f64| std::array::from_fn(|i| state[i] + k[i] * h);
    let k1 = rate(state);
    let k2 = rate(add(k1, step / 2.0));
    let k3 = rate(add(k2, step / 2.0));
    let k4 = rate(add(k3, step));
    std::array::from_fn(|i| {
        state[i] + step / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i])
    })
}

/// The size and shape of an orbit, from a state in its plane.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub a: f64,
    pub e: f64,
}

impl Shape {
    pub fn of(mu: f64, position: DVec2, velocity: DVec2) -> Self {
        let r = position.length();
        let energy = velocity.length_squared() / 2.0 - mu / r;
        let momentum = position.perp_dot(velocity);
        Self {
            a: -mu / (2.0 * energy),
            e: (1.0 + 2.0 * energy * momentum * momentum / (mu * mu))
                .max(0.0)
                .sqrt(),
        }
    }

    pub fn between(periapsis: f64, apoapsis: f64) -> Self {
        Self {
            a: (periapsis + apoapsis) / 2.0,
            e: (apoapsis - periapsis) / (apoapsis + periapsis),
        }
    }

    /// The distance at a true anomaly.
    pub fn radius(self, anomaly: f64) -> f64 {
        self.a * (1.0 - self.e * self.e) / (1.0 + self.e * anomaly.cos())
    }

    pub fn periapsis(self) -> f64 {
        self.a * (1.0 - self.e)
    }

    pub fn apoapsis(self) -> f64 {
        self.a * (1.0 + self.e)
    }

    pub fn speed(self, mu: f64, r: f64) -> f64 {
        (mu * (2.0 / r - 1.0 / self.a)).sqrt()
    }

    pub fn period(self, mu: f64) -> f64 {
        std::f64::consts::TAU * (self.a.powi(3) / mu).sqrt()
    }
}

/// One moment of a flight in the plane of the orbit.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub time: f64,
    pub position: DVec2,
    pub velocity: DVec2,
    /// Nose above the horizon and nose above the path through the air, in radians.
    pub pitch: f64,
    pub attack: f64,
}

impl Moment {
    pub fn altitude(&self) -> f64 {
        self.position.length() - earth().radius
    }

    /// The velocity relative to the turning air.
    pub fn air_velocity(&self, wind: f64) -> DVec2 {
        self.velocity - self.position.perp() * wind
    }

    /// The angle of the path above the horizon, relative to the air.
    pub fn climb(&self, wind: f64) -> f64 {
        let up = self.position.normalize();
        let air = self.air_velocity(wind);
        air.dot(up).atan2(-air.dot(up.perp()))
    }

    #[cfg(test)]
    pub fn shape(&self) -> Shape {
        Shape::of(earth().mu(), self.position, self.velocity)
    }

    /// The distance over the ground since the angle 0, in meters.
    pub fn downrange(&self, wind: f64) -> f64 {
        let angle = self
            .position
            .x
            .atan2(self.position.y)
            .rem_euclid(std::f64::consts::TAU);
        (angle - wind.abs() * self.time) * earth().radius
    }
}

/// The turning of the Earth, seen in the plane of an orbit with this inclination, in
/// rad/s. Positive angles are counterclockwise, and all ships fly clockwise.
pub fn wind(inclination: f64) -> f64 {
    -std::f64::consts::TAU / earth().rotation * inclination.cos()
}

/// The climb of Chapter 21, as the simulator has flown it.
pub struct Ascent {
    pub moments: Vec<Moment>,
    pub wind: f64,
    /// What the pilot does, and the indices in `moments`.
    pub events: Vec<(&'static str, usize)>,
}

/// Reads the log of the example `manual_ch21`: from the runway to a circular orbit with
/// this inclination.
pub fn ascent(inclination: f64) -> Ascent {
    const LOG: &str = include_str!("../../../../volume-3/code/output/manual_ch21.txt");
    let wind = wind(inclination);
    let number = |word: &str| -> f64 {
        let word = word.trim_end_matches('°');
        word.parse().expect("a number in the log")
    };
    let rows = LOG
        .lines()
        .skip_while(|line| !line.contains("from the center of the Earth"))
        .skip(2);
    let (mut moments, mut events) = (Vec::new(), Vec::new());
    for (index, row) in rows.enumerate() {
        // The units have words of their own.
        let mut words = row.split_whitespace();
        let mut next = |unit: usize| {
            let value = number(words.next().expect("a column of the log"));
            words.by_ref().take(unit).for_each(drop);
            value
        };
        let [time, altitude] = [next(1), next(1)];
        let angle = next(0).to_radians();
        let [ahead, rise] = [next(1), next(1)];
        let pitch = next(0).to_radians();
        // Clockwise, from the y axis.
        let up = v(angle.sin(), angle.cos());
        let mut now = Moment {
            time,
            position: up * (earth().radius + altitude * 1e3),
            velocity: up * rise - up.perp() * ahead,
            pitch,
            attack: 0.0,
        };
        now.attack = pitch - now.climb(wind);
        moments.push(now);
        // The event stands behind two spaces, the last thing in its line.
        let (_, event) = row.rsplit_once("kg").unwrap_or_default();
        if !event.trim().is_empty() {
            events.push((event.trim(), index));
        }
    }
    Ascent {
        moments,
        wind,
        events,
    }
}

impl Ascent {
    pub fn event(&self, name: &str) -> &Moment {
        let index = self.events.iter().find(|event| event.0 == name);
        &self.moments[index.expect("the event has happened").1]
    }
}

/// Compares a computed number with the one that the manual quotes. `within` is half a step
/// of its last digit, or a little more.
#[cfg(test)]
#[track_caller]
pub fn quoted(name: &str, computed: f64, text: f64, within: f64) {
    assert!(
        (computed - text).abs() <= within,
        "{name}: computed {computed}, quoted {text}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_climb_of_chapter_21() {
        let flight = ascent(51.6f64.to_radians());
        let speed = |m: &Moment| m.air_velocity(flight.wind).length();
        for (event, time, altitude) in [
            ("pull", 18.0, 0.0),
            ("in the air", 26.0, 0.0),
            ("nose to 70°", 84.0, 4.1),
            ("nose to 20°", 178.0, 30.0),
            ("engines off", 723.0, 93.9),
            ("second burn", 2_542.0, 359.9),
            ("in orbit", 2_548.0, 359.9),
        ] {
            let moment = flight.event(event);
            quoted(event, moment.time, time, 0.5);
            quoted(event, moment.altitude() / 1e3, altitude, 0.05);
        }
        // Seen from the plane of the orbit, the plane of the runway turns to the side.
        let end = flight.event("engines off");
        quoted("speed at the end", speed(end), 7_623.0, 10.0);
        let shape = end.shape();
        quoted("highest point", shape.apoapsis() / 1e6, 6.731, 0.0005);
        let [before, after] =
            ["second burn", "in orbit"].map(|name| flight.event(name));
        let gained = after.velocity.length() - before.velocity.length();
        quoted("second burn", gained, 102.0, 0.5);
    }

    #[test]
    fn delta_v_and_fuel_are_inverse() {
        let fuel = glider::fuel(glider::FULL, 3_130.0);
        quoted(
            "there and back",
            glider::delta_v(glider::FULL, fuel),
            3_130.0,
            1e-6,
        );
        quoted(
            "a full tank",
            glider::delta_v(glider::FULL, glider::MAIN_TANK) / 1e3,
            29.3,
            0.05,
        );
    }
}
