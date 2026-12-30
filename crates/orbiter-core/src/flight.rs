//! One step of a ship that falls among moving bodies.
//!
//! Port of: Src/Orbiter/Rigidbody.cpp, Src/Orbiter/Psys.cpp, Src/Orbiter/Celbody.cpp
//! Not ported: the turn of the ship by gravity, which is in `rigid.rs`

use std::sync::Arc;

use glam::DVec3;

use crate::constants::DAY;
use crate::ephemeris::between;
use crate::gravity::{StateVector, pull};
use crate::harmonics::Harmonics;
use crate::integrators::{Plan, falling};
use crate::sources::{Source, dominant};
use crate::system::Spin;

// ANCHOR: field
/// A body that pulls, while it moves through a step.
#[derive(Clone, Debug)]
pub struct Attractor {
    /// Its gravitational parameter, in m³/s².
    pub mu: f64,
    /// Its states at the beginning and at the end of the step.
    pub ends: [StateVector; 2],
    /// Its lumps, if it is not a ball.
    pub lumps: Option<Lumps>,
}

/// A field that turns with its body.
#[derive(Clone, Debug)]
pub struct Lumps {
    /// The waves of the field.
    pub field: Arc<Harmonics>,
    /// The rotation of the body.
    pub spin: Spin,
}

/// Everything that pulls during a step.
#[derive(Clone, Debug, Default)]
pub struct Field {
    /// The date at the beginning, as a Modified Julian Date.
    pub date: f64,
    /// The length of the step, in seconds.
    pub step: f64,
    /// The bodies. Their order is the order in which their pulls are added.
    pub bodies: Vec<Attractor>,
}
// ANCHOR_END: field

impl Field {
    // ANCHOR: seen
    /// The state of a body in the global frame, `time` seconds after the beginning.
    // DIVERGES: the original halves the step up to six times and mixes angles and
    // distances (`CelestialBody::InterpolatePosition`). It does not use the velocities.
    fn state(&self, index: usize, time: f64) -> StateVector {
        let [start, end] = self.bodies[index].ends;
        match time {
            0.0 => start,
            _ if time == self.step => end,
            _ => between([start, end], self.step, time / self.step),
        }
    }

    /// The state of the body `index` as seen from the body `center`, `time` seconds after
    /// the beginning of the step.
    pub fn seen(&self, center: usize, index: usize, time: f64) -> StateVector {
        self.state(index, time) - self.state(center, time)
    }
    // ANCHOR_END: seen

    // ANCHOR: acceleration
    /// The acceleration of a ship at `position`, both as seen from the body `center`.
    pub fn acceleration(&self, center: usize, time: f64, position: DVec3) -> DVec3 {
        pull(-position, self.bodies[center].mu)
            + self.disturbance(center, time, position)
    }

    /// What is left of the acceleration without the pull of a ball in the `center`: the
    /// tides of all others, and the lumps.
    pub fn disturbance(&self, center: usize, time: f64, position: DVec3) -> DVec3 {
        let origin = self.state(center, time).position;
        let sources = self.sources(time, origin).enumerate();
        let tides = sources
            .filter(|(index, _)| *index != center)
            .map(|(_, source)| source.tide(position))
            .sum();
        match &self.bodies[center].lumps {
            Some(Lumps { field, spin }) => {
                let axes = spin.attitude_at(self.date + time / DAY);
                axes * field.sum(axes.inverse() * position).1 + tides
            }
            None => tides,
        }
    }
    // ANCHOR_END: acceleration

    /// All bodies as they are after some time, as seen from `origin`.
    fn sources(&self, time: f64, origin: DVec3) -> impl Iterator<Item = Source> {
        self.bodies
            .iter()
            .enumerate()
            .map(move |(index, body)| Source {
                position: self.state(index, time).position - origin,
                mu: body.mu,
            })
    }

    /// The part of a body in the sum of all pulls at a place, both as seen from this
    /// body, at the beginning of the step.
    /// C++: `PlanetarySystem::GetGravityContribution`.
    pub fn share(&self, center: usize, position: DVec3) -> f64 {
        let place = self.state(center, 0.0).position + position;
        let pulls = || {
            let sources = self.sources(0.0, place);
            sources.map(|source| source.pull(DVec3::ZERO).length())
        };
        pulls().nth(center).unwrap_or(0.0) / pulls().sum::<f64>()
    }

    /// The body that pulls the most at a place in the global frame, after some time.
    fn strongest(&self, time: f64, place: DVec3) -> Option<usize> {
        let sources: Vec<_> = self.sources(time, place).collect();
        dominant(DVec3::ZERO, &sources).map(|(index, _)| index)
    }
}

// ANCHOR: flight
/// A ship that falls: the body to which it refers, and its state as seen from there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    /// The body, as an index into [`Field::bodies`]. C++: `RigidBody::cbody`.
    pub center: usize,
    /// The state. C++: `cpos`, `cvel`.
    pub state: StateVector,
}

impl Flight {
    /// The flight of a ship with this state in the global frame at the beginning of the
    /// step. `None` if there is no body at all.
    pub fn new(ship: StateVector, field: &Field) -> Option<Self> {
        let center = field.strongest(0.0, ship.position)?;
        Some(Self {
            center,
            state: ship - field.state(center, 0.0),
        })
    }

    /// The flight at the end of the step. C++: `RigidBody::Update`.
    pub fn after(self, field: &Field) -> Self {
        if field.step == 0.0 {
            return self;
        }
        // The ship does not turn yet, so only the length of the step decides.
        let Plan { method, substeps } = Plan::choose(field.step, 0.0);
        let part = field.step / f64::from(substeps);
        let state = (0..substeps).fold(self.state, |state, number| {
            let begin = f64::from(number) * part;
            let rate = falling(|time, position| {
                field.acceleration(self.center, begin + time, position)
            });
            method.step(state, part, rate)
        });
        Self { state, ..self }
    }

    /// The same flight at the end of the step, as seen from the body that pulls the most.
    /// C++: `VesselBase::UpdateProxies`.
    pub fn from_strongest(self, field: &Field) -> Self {
        let place = self.state.position + field.state(self.center, field.step).position;
        match field.strongest(field.step, place) {
            Some(center) if center != self.center => Self {
                center,
                state: self.state + field.seen(center, self.center, field.step),
            },
            _ => self,
        }
    }
}
// ANCHOR_END: flight

#[cfg(test)]
mod tests {
    use orbiter_golden::assert_near;

    use super::*;
    use crate::elements::{Elements, Orbit};

    const EARTH: f64 = 3.986e14;
    const MOON: f64 = 4.9028e12;
    const EARTH_AND_MOON: f64 = EARTH + MOON;

    fn moon_orbit() -> Orbit {
        let elements = Elements {
            semi_major_axis: 3.844e8,
            eccentricity: 0.055,
            inclination: 0.09,
            ..Elements::default()
        };
        Orbit::new(elements, EARTH_AND_MOON)
    }

    /// The Earth and the Moon, both around their center of mass, which moves through space.
    fn field(start: f64, step: f64) -> Field {
        let share = MOON / EARTH_AND_MOON;
        let drift = DVec3::new(1.0e4, 0.0, 2.8e4);
        let ends = [start, start + step].map(|time| {
            let moon = moon_orbit().state_at(time);
            let center = StateVector {
                position: DVec3::new(1.5e11, 0.0, 0.0) + drift * time,
                velocity: drift,
            };
            [center - moon * share, center + moon * (1.0 - share)]
        });
        let body = |index: usize, mu: f64| Attractor {
            mu,
            ends: ends.map(|bodies| bodies[index]),
            lumps: None,
        };
        Field {
            date: 0.0,
            step,
            bodies: vec![body(0, EARTH), body(1, MOON)],
        }
    }

    /// A flight around the Moon for some steps, always relative to the body `center`.
    fn around_the_moon(center: usize, steps: u32, step: f64) -> StateVector {
        let moon = field(0.0, 0.0).seen(center, 1, 0.0);
        let radius = 2.0e6;
        let speed = (MOON / radius).sqrt();
        let around = StateVector {
            position: DVec3::X * radius,
            velocity: DVec3::new(0.0, 0.3, 1.0).normalize() * speed,
        };
        let start = Flight {
            center,
            state: moon + around,
        };
        let end = (0..steps).fold(start, |flight, number| {
            flight.after(&field(f64::from(number) * step, step))
        });
        end.state - field(f64::from(steps) * step, 0.0).seen(center, 1, 0.0)
    }

    #[test]
    fn alone_with_one_body_a_ship_follows_kepler() {
        let start = StateVector {
            position: DVec3::X * 7e6,
            velocity: DVec3::new(0.0, 1e3, 7.6e3),
        };
        let still = Attractor {
            mu: EARTH,
            ends: [StateVector::default(); 2],
            lumps: None,
        };
        let mut flight = Flight {
            center: 0,
            state: start,
        };
        let field = Field {
            step: 20.0,
            bodies: vec![still],
            ..Field::default()
        };
        for _ in 0..300 {
            flight = flight.after(&field);
        }
        let expected = Orbit::from_state(start, EARTH).state_at(6000.0);
        let error = flight.state.position - expected.position;
        assert!(error.length() < 0.01, "{}", error.length());
    }

    // ANCHOR: test_center
    #[test]
    fn it_does_not_matter_to_whom_a_flight_refers() {
        // Two hours at the Moon, once relative to the Earth and once to the Moon.
        let from_earth = around_the_moon(0, 360, 20.0);
        let from_moon = around_the_moon(1, 360, 20.0);
        let error = from_earth.position - from_moon.position;
        assert!(error.length() < 0.01, "{}", error.length());
    }
    // ANCHOR_END: test_center

    #[test]
    fn a_flight_changes_to_the_strongest_body() {
        let field = field(0.0, 60.0);
        let moon = field.seen(0, 1, 60.0);
        for (distance, center) in [(2e6, 1), (8e7, 0)] {
            let away = StateVector {
                position: DVec3::Y * distance,
                velocity: DVec3::Z,
            };
            let flight = Flight {
                center: 0,
                state: moon + away,
            };
            let changed = flight.from_strongest(&field);
            assert_eq!(changed.center, center);
            let back = changed.state - field.seen(center, 0, 60.0);
            assert_near(back.position, flight.state.position.into(), 1e-12);
            assert_near(back.velocity, flight.state.velocity.into(), 1e-12);
        }
    }

    #[test]
    fn a_world_that_stands_still_changes_nothing() {
        let flight = Flight {
            center: 0,
            state: StateVector {
                position: DVec3::X * 7e6,
                velocity: DVec3::Z * 7e3,
            },
        };
        assert_eq!(flight.after(&field(0.0, 0.0)), flight);
    }
}
