//! Where a ship will be if its engines stay silent.
//!
//! Port of: Src/Orbiter/MfdTransfer.cpp
//!
//! The original has a second integrator in its Transfer MFD. Here the ship of a forecast is
//! moved by the same function as the ship of the simulation.

use glam::DVec3;

use crate::constants::DAY;
use crate::elements::Orbit;
use crate::flight::{Field, Flight};
use crate::gravity::StateVector;

// ANCHOR: forecast
/// A flight that is computed in advance, as fast as the computer can.
#[derive(Clone, Debug)]
pub struct Forecast {
    /// What pulls during the last step.
    field: Field,
    /// The ship at its end.
    flight: Flight,
}

impl Forecast {
    /// Begins with a ship in the global frame, at the end of the step of a field. `None` if
    /// there is no body at all.
    pub fn new(ship: StateVector, mut field: Field) -> Option<Self> {
        field.go_to_end();
        let flight = Flight::new(ship, &field)?;
        Some(Self { field, flight })
    }

    /// The date that the forecast has reached.
    pub fn date(&self) -> f64 {
        self.field.date + self.field.step / DAY
    }

    /// The body to which the flight refers now, as an index into the bodies of the field.
    pub fn center(&self) -> usize {
        self.flight.center
    }

    /// The motion of the ship as seen from a body.
    pub fn seen_from(&self, body: usize) -> StateVector {
        let center = self.field.seen(body, self.flight.center, self.field.step);
        self.flight.state + center
    }

    /// Goes on for so long that the velocity changes by about `change` m/s. The
    /// function says where all bodies are at a date.
    /// C++: `Instrument_Transfer::CalcStep`.
    pub fn go_on(&mut self, change: f64, sky: impl FnOnce(f64) -> Vec<StateVector>) {
        self.fly(self.time_for(change), sky);
    }

    /// Goes on until a date, in steps that change the velocity by `change` m/s or less.
    pub fn go_to(
        &mut self,
        end: f64,
        change: f64,
        mut sky: impl FnMut(f64) -> Vec<StateVector>,
    ) {
        while self.date() < end {
            let rest = (end - self.date()) * DAY;
            self.fly(self.time_for(change).min(rest), &mut sky);
        }
    }

    /// The seconds in which the pull changes the velocity by this many m/s.
    fn time_for(&self, change: f64) -> f64 {
        let Flight { center, state } = self.flight;
        let time = self.field.step;
        let pull = self.field.acceleration(center, time, state.position);
        change / pull.length()
    }

    /// One step.
    fn fly(&mut self, seconds: f64, sky: impl FnOnce(f64) -> Vec<StateVector>) {
        self.field.go_to_end();
        self.field.step = seconds;
        let states = sky(self.date());
        for (body, state) in self.field.bodies.iter_mut().zip(states) {
            body.ends[1] = state;
        }
        let flight = self.flight.after(&self.field);
        self.flight = flight.from_strongest(&self.field);
    }
}

impl Field {
    /// The same bodies at the end of the step, as the beginning of the next one.
    fn go_to_end(&mut self) {
        self.date += self.step / DAY;
        self.step = 0.0;
        for body in &mut self.bodies {
            body.ends = [body.ends[1]; 2];
        }
    }
}
// ANCHOR_END: forecast

// ANCHOR: visit
/// The moment in which a ship is nearest to a body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Visit {
    /// The date of this moment.
    pub date: f64,
    /// The orbit around the body then. Far away from the body it says nothing.
    pub orbit: Orbit,
    /// The angular momentum around the body, for each kilogram of the ship.
    pub momentum: DVec3,
}

impl Forecast {
    /// Goes on until the ship has passed a body with this radius, or until it is in it. If
    /// it does not come near before the date `end`, the nearest place until then counts.
    pub fn visit(
        &mut self,
        (body, radius): (usize, f64),
        end: f64,
        mut sky: impl FnMut(f64) -> Vec<StateVector>,
    ) -> Visit {
        /// Shorter steps move the lowest point above the Moon by less than 20 meters.
        const CHANGE: f64 = 40.0;
        let mut nearest = (self.date(), self.seen_from(body));
        while self.date() < end {
            self.go_on(CHANGE, &mut sky);
            let state = self.seen_from(body);
            let [now, least] = [state, nearest.1].map(|seen| seen.position.length());
            if now < least {
                nearest = (self.date(), state);
            }
            if now > 2.0 * least || now < radius {
                break;
            }
        }
        let (date, state) = nearest;
        let orbit = Orbit::from_state(state, self.field.bodies[body].mu);
        let mut rest = orbit.time_to_periapsis(0.0);
        // On a closed orbit this is the next passage. The nearest one can be over already.
        if let Some(period) = orbit.period().filter(|period| rest > period / 2.0) {
            rest -= period;
        }
        Visit {
            date: date + rest / DAY,
            orbit,
            momentum: state.angular_momentum(),
        }
    }
}
// ANCHOR_END: visit

// ANCHOR: miss
impl Visit {
    /// By how many meters the ship misses a goal: to pass the body at the distance `radius`
    /// from its center, and to go around it in the sense of a normal.
    ///
    /// The number changes its sign when the path goes over from one side of the body to the
    /// other, and it is small only at the goal.
    pub fn miss(&self, radius: f64, normal: DVec3) -> f64 {
        // At the lowest point the angular momentum is the distance times the speed. For the
        // speed it is enough to know the energy.
        let distance = self.momentum.length() / self.orbit.speed(radius);
        distance.copysign(self.momentum.dot(normal)) - radius
    }
}

/// Changes a number until a function of it is almost zero, beginning with two trials at a
/// distance of `nudge`. The line through the last two results leads to the next trial.
pub fn aim(
    first: f64,
    nudge: f64,
    tolerance: f64,
    miss: impl Fn(f64) -> f64,
) -> Option<f64> {
    const TRIALS: u32 = 20;
    let mut old = miss(first);
    if old.abs() < tolerance {
        return Some(first);
    }
    let (mut number, mut change) = (first + nudge, nudge);
    for _ in 0..TRIALS {
        let new = miss(number);
        if new.abs() < tolerance {
            return Some(number);
        }
        let slope = (new - old) / change;
        change = -new / slope;
        number += change;
        old = new;
    }
    None
}
// ANCHOR_END: miss

#[cfg(test)]
mod tests {
    use std::f64::consts::TAU;

    use super::*;
    use crate::flight::Attractor;

    const EARTH: f64 = 3.986e14;
    const MOON: f64 = 4.9e12;
    const FAR: f64 = 3.844e8;

    /// The Earth and a Moon with this mass, on circles around their common center of mass.
    fn sky(moon: f64) -> impl Fn(f64) -> Vec<StateVector> + Copy {
        let sum = EARTH + moon;
        let rate = (sum / FAR.powi(3)).sqrt();
        move |date| {
            let (sin, cos) = (rate * date * DAY).sin_cos();
            // The share of the distance that lies on the other side of the center of mass.
            let shares = [-moon / sum, EARTH / sum];
            let states = shares.map(|share| StateVector {
                position: share * FAR * DVec3::new(cos, 0.0, sin),
                velocity: share * rate * FAR * DVec3::new(-sin, 0.0, cos),
            });
            states.to_vec()
        }
    }

    fn field(moon: f64) -> Field {
        let bodies = [EARTH, moon].into_iter().zip(sky(moon)(0.0));
        let bodies = bodies.map(|(mu, state)| Attractor {
            mu,
            ends: [state; 2],
            lumps: None,
        });
        Field {
            bodies: bodies.collect(),
            ..Field::default()
        }
    }

    /// A ship 300 kilometers above the Earth that has just left its circle.
    fn leaving(angle: f64, burn: f64) -> StateVector {
        const RADIUS: f64 = 6.671e6;
        let speed = (EARTH / RADIUS).sqrt() + burn;
        let (sin, cos) = angle.sin_cos();
        StateVector {
            position: RADIUS * DVec3::new(cos, 0.0, sin),
            velocity: speed * DVec3::new(-sin, 0.0, cos),
        }
    }

    /// A flight that begins at an angle from the direction of the Moon.
    fn moonward(angle: f64) -> Forecast {
        let ship = sky(MOON)(0.0)[0] + leaving(angle, 3_110.0);
        Forecast::new(ship, field(MOON)).unwrap()
    }

    #[test]
    fn a_forecast_without_a_moon_is_keplers_ellipse() {
        let ship = leaving(0.0, 3_000.0);
        let orbit = Orbit::from_state(ship, EARTH);
        let mut forecast = Forecast::new(ship, field(0.0)).unwrap();
        forecast.go_to(3.0, 10.0, sky(0.0));
        assert_eq!(forecast.date(), 3.0);
        let expected = orbit.state_at(3.0 * DAY).position;
        let error = forecast.seen_from(0).position.distance(expected);
        assert!(error < 5.0, "{error}");
    }

    // ANCHOR: test_aim
    #[test]
    fn a_ship_passes_the_moon_on_the_side_that_we_want() {
        const RADIUS: f64 = 1.738e6;
        const GOAL: f64 = RADIUS + 250e3;
        // The speed is given. The place of the burn decides where the ship passes the Moon.
        let fly = |angle| {
            let mut start = moonward(angle);
            start.visit((1, RADIUS), 10.0, sky(MOON))
        };
        // Around the Moon in the same sense as around the Earth, and the other way.
        for normal in [DVec3::Y, DVec3::NEG_Y] {
            let angle = aim(-2.3, 0.01, 1.0, |angle| fly(angle).miss(GOAL, normal));
            let visit = fly(angle.unwrap());
            let error = visit.orbit.periapsis_distance() - GOAL;
            assert!(error.abs() < 1.0, "{error}");
            assert!(visit.momentum.dot(normal) > 0.0);
            // Half an ellipse, the slowest flight, takes five days.
            assert!((3.0..5.0).contains(&visit.date), "{}", visit.date);
            assert!(!visit.orbit.is_closed());
        }
    }
    // ANCHOR_END: test_aim

    // ANCHOR: test_steps
    #[test]
    fn longer_steps_lead_to_the_same_place() {
        // This ship passes the Moon at a height of about 250 kilometers.
        let [long, short] = [40.0, 5.0].map(|change| {
            let mut flight = moonward(-2.187_93);
            let mut nearest = flight.seen_from(1);
            while flight.date() < 5.0 {
                flight.go_on(change, sky(MOON));
                let seen = flight.seen_from(1);
                if seen.position.length() < nearest.position.length() {
                    nearest = seen;
                }
            }
            Orbit::from_state(nearest, MOON).periapsis_distance()
        });
        assert!((long - short).abs() < 1.0, "{long} {short}");
    }
    // ANCHOR_END: test_steps

    #[test]
    fn aiming_finds_a_zero_or_gives_up() {
        let angle = aim(2.0, 0.1, 1e-12, f64::sin).unwrap();
        assert!((angle - TAU / 2.0).abs() < 1e-12);
        assert_eq!(aim(2.0, 0.1, 1e-12, |x| x * x + 1.0), None);
    }
}
