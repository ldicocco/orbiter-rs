//! Steps that are so long that a ship moves through a large part of its orbit.
//!
//! Port of: Src/Orbiter/Rigidbody.cpp, Src/Orbiter/BodyIntegrator.cpp
//! Not ported: the original's version of Encke's method, which has mistakes and is switched
//!   off (Volume 1, Chapter 18)

use std::f64::consts::TAU;

use glam::DVec3;

use crate::elements::Orbit;
use crate::flight::{Field, Flight};
use crate::gravity::StateVector;
use crate::integrators::{Method, falling};
use crate::sources::Source;

// ANCHOR: modes
/// What happens to a ship when a step covers a large part of its orbit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LongSteps {
    /// Nothing special: the integrators do what they can.
    /// C++: `StabiliseOrbits = FALSE`.
    Integrate,
    /// The ship follows its ellipse, and everything that disturbs it is forgotten. This is
    /// what the original does.
    #[default]
    Ellipse,
    /// The ship follows its ellipse, and the integrators compute how far it gets away from
    /// there.
    Encke,
}
// ANCHOR_END: modes

impl Flight {
    // ANCHOR: decide
    /// The part of a revolution that the ship covers in a step, if its orbit were a circle.
    /// C++: `RigidBody::ostep`.
    pub fn part_of_revolution(&self, step: f64) -> f64 {
        self.state.velocity.length() * step / (TAU * self.state.position.length())
    }

    /// Whether the ship should follow an ellipse during this step: the step is long, nearly
    /// all gravity comes from one body, and the ship does not just fall straight down.
    pub fn is_long(&self, field: &Field) -> bool {
        const LONGEST_PART: f64 = 0.01;
        const LARGEST_DISTURBANCE: f64 = 0.05;
        // The height of the conic above its focus, which is zero for a straight line.
        let parameter = self.state.angular_momentum().length_squared()
            / field.bodies[self.center].mu;
        parameter > 1e-6 * self.state.position.length()
            && self.part_of_revolution(field.step) > LONGEST_PART
            && field.share(self.center, self.state.position) > 1.0 - LARGEST_DISTURBANCE
    }

    /// The flight at the end of the step, with a method that suits its length.
    /// C++: `RigidBody::Update`.
    pub fn after_any(self, field: &Field, long_steps: LongSteps) -> Self {
        if !self.is_long(field) {
            return self.after(field);
        }
        match long_steps {
            LongSteps::Integrate => self.after(field),
            LongSteps::Ellipse => {
                self.along_ellipse(field.bodies[self.center].mu, field.step)
            }
            LongSteps::Encke => self.around_ellipse(field),
        }
    }
    // ANCHOR_END: decide

    /// The flight after some time, if there were nothing but the central body. The time can
    /// have any length and may be negative.
    pub fn along_ellipse(self, mu: f64, time: f64) -> Self {
        Self {
            state: Orbit::from_state(self.state, mu).state_at(time),
            ..self
        }
    }

    // ANCHOR: encke
    /// The flight at the end of the step, by Encke's method.
    // DIVERGES: the original's version forgets a term, does not subtract the pull of the
    // others at the central body, and loses the last column of its table. See Volume 1,
    // Chapter 18.
    pub fn around_ellipse(self, field: &Field) -> Self {
        /// Thirty steps per revolution keep the error below a millimeter per day.
        const PARTS_PER_REVOLUTION: f64 = 30.0;
        const MOST_PARTS: f64 = 100.0;

        let mu = field.bodies[self.center].mu;
        let parts = self.part_of_revolution(field.step) * PARTS_PER_REVOLUTION;
        let parts = parts.ceil().clamp(1.0, MOST_PARTS);
        let part = field.step / parts;
        let state = (0..parts as u32).fold(self.state, |state, number| {
            let begin = f64::from(number) * part;
            // A new ellipse for each part, so the deviation begins at zero.
            let ellipse = Orbit::from_state(state, mu);
            let rate = falling(|time, deviation: DVec3| {
                let expected = ellipse.state_at(time).position;
                let place = expected + deviation;
                // The planet, as seen from the place on the ellipse.
                let planet = Source {
                    position: -expected,
                    mu,
                };
                planet.tide(deviation)
                    + field.disturbance(self.center, begin + time, place)
            });
            let deviation = Method::Rk8.step(StateVector::default(), part, rate);
            ellipse.state_at(part) + deviation
        });
        Self { state, ..self }
    }
    // ANCHOR_END: encke
}

#[cfg(test)]
mod tests {
    use orbiter_golden::{assert_close, assert_near, cases, number, numbers, section};

    use super::*;
    use crate::flight::Attractor;

    const EARTH: f64 = 3.986e14;
    const MOON: f64 = 4.9028e12;

    fn low() -> StateVector {
        StateVector {
            position: DVec3::X * 6.778e6,
            velocity: DVec3::new(100.0, 6.0e3, 4.8e3),
        }
    }

    /// The Earth in the origin, and a Moon that flies past in a straight line.
    fn field(start: f64, step: f64, moon: f64) -> Field {
        let still = Attractor {
            mu: EARTH,
            ends: [StateVector::default(); 2],
            lumps: None,
        };
        let passing = StateVector {
            position: DVec3::new(3.0e8, 0.0, -2.0e8),
            velocity: DVec3::new(300.0, 0.0, 900.0),
        };
        let ends = [start, start + step].map(|time| StateVector {
            position: passing.position + passing.velocity * time,
            ..passing
        });
        Field {
            date: 0.0,
            step,
            bodies: vec![
                still,
                Attractor {
                    mu: moon,
                    ends,
                    lumps: None,
                },
            ],
        }
    }

    // ANCHOR: test_golden
    #[test]
    fn the_ellipse_is_the_originals_stabilized_step() {
        let golden = &section("dynamics", "encke");
        for case in cases(golden) {
            let step = number(&case["simdt"]);
            let mu = number(&case["mu_body"]);
            let mut flight = Flight {
                center: 0,
                state: StateVector {
                    position: numbers(&case["pos0"]).into(),
                    velocity: numbers(&case["vel0"]).into(),
                },
            };
            for golden in cases(&case["states"]) {
                flight = flight.along_ellipse(mu, step);
                assert_near(flight.state.position, numbers(&golden["pos"]), 1e-10);
                assert_near(flight.state.velocity, numbers(&golden["vel"]), 1e-10);
            }
        }
    }
    // ANCHOR_END: test_golden

    // ANCHOR: test_push
    #[test]
    fn the_original_moves_a_pushed_ship_backward() {
        let golden = &section("dynamics", "encke_push");
        let [_, push, _] = numbers(&golden["push"]);
        for case in cases(&golden["cases"]) {
            let step = number(&case["simdt"]);
            let [_, faster, _] = numbers(&case["faster"]);
            let [_, away, _] = numbers(&case["away"]);
            assert_close(faster, push * step, 1e-9);
            // It should be 0.5.
            assert_close(away / (push * step * step), -0.306_273_81, 1e-7);
        }
    }
    // ANCHOR_END: test_push

    #[test]
    fn without_disturbance_the_deviation_stays_zero() {
        let start = Flight {
            center: 0,
            state: low(),
        };
        let alone = field(0.0, 1500.0, 0.0);
        let ellipse = start.along_ellipse(EARTH, 1500.0);
        let encke = start.around_ellipse(&alone);
        assert_near(encke.state.position, ellipse.state.position.into(), 1e-12);
    }

    // ANCHOR: test_steps
    #[test]
    fn long_steps_and_short_ones_agree() {
        // A day, with a Moon that is a thousand times too heavy.
        let fly = |step: f64, method: fn(Flight, &Field) -> Flight| {
            let start = Flight {
                center: 0,
                state: low(),
            };
            let steps = (86_400.0 / step) as u32;
            (0..steps).fold(start, |flight, number| {
                let begin = f64::from(number) * step;
                method(flight, &field(begin, step, 1000.0 * MOON))
            })
        };
        let truth = fly(10.0, Flight::around_ellipse).state.position;
        let error = |step: f64, method: fn(Flight, &Field) -> Flight| {
            (fly(step, method).state.position - truth).length()
        };
        let direct = error(10.0, Flight::after);
        let long = error(1600.0, Flight::around_ellipse);
        let alone = error(1600.0, |flight, field| {
            flight.along_ellipse(EARTH, field.step)
        });
        assert!(direct < 1e-4 && long < 1e-4, "{direct} {long}");
        // The ellipse alone is far off.
        assert!(alone > 1e4, "{alone}");
    }
    // ANCHOR_END: test_steps

    #[test]
    fn a_ship_that_falls_straight_down_stays_finite() {
        let flight = Flight {
            center: 0,
            state: StateVector {
                position: DVec3::X * 7e6,
                velocity: DVec3::X * -3e3,
            },
        };
        for mode in [LongSteps::Integrate, LongSteps::Ellipse, LongSteps::Encke] {
            let end = flight.after_any(&field(0.0, 600.0, MOON), mode).state;
            assert!(
                end.position.is_finite() && end.velocity.is_finite(),
                "{mode:?}"
            );
        }
    }

    #[test]
    fn the_length_of_the_step_and_the_share_decide() {
        let flight = Flight {
            center: 0,
            state: low(),
        };
        // One percent of a revolution of 92 minutes is 55 seconds.
        assert!(!flight.is_long(&field(0.0, 50.0, MOON)));
        assert!(flight.is_long(&field(0.0, 60.0, MOON)));
        // Nobody has a clear majority with such a Moon.
        assert!(!flight.is_long(&field(0.0, 60.0, 1e5 * MOON)));
    }
}
