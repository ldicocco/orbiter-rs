//! How a rigid ship turns, and how it turns while it falls.
//!
//! Port of: Src/Orbiter/Rigidbody.cpp, Src/Orbiter/BodyIntegrator.cpp
//! Not ported: the last resort against a spin that explodes (`vmag_max`), which these
//!   integrators do not need; ships that are docked to each other (`composite.rs`)

use glam::{DQuat, DVec3};

use crate::attitude::change;
use crate::encke::LongSteps;
use crate::flight::{Field, Flight};
use crate::frames::turn;
use crate::gravity::StateVector;
use crate::integrators::{Kicked, Method, Motion, Plan, Rate};
use crate::system::Spin;

// ANCHOR: turning
/// How a ship points, and how it turns.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Turning {
    /// Takes a direction from the ship's axes to those of the global frame.
    /// C++: `StateVectors::Q`, `R`.
    pub attitude: DQuat,
    /// The angular velocity about the ship's own axes, in radians per second.
    /// C++: `StateVectors::omega`.
    pub spin: DVec3,
}
// ANCHOR_END: turning

// ANCHOR: body
/// What a ship is for a torque.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigidBody {
    /// The moments of inertia about the ship's three axes, per kilogram, in m².
    /// C++: `RigidBody::pmi`.
    pub inertia: DVec3,
    /// How strongly every spin is braked while planets turn the ship, in seconds.
    /// C++: `RigidBody::tidaldamp`.
    pub damping: f64,
}

impl RigidBody {
    /// The angular momentum per kilogram, along the ship's axes, in m²/s.
    pub fn angular_momentum(&self, spin: DVec3) -> DVec3 {
        self.inertia * spin
    }

    /// The energy of the turn per kilogram, in J/kg.
    pub fn energy(&self, spin: DVec3) -> f64 {
        spin.dot(self.angular_momentum(spin)) / 2.0
    }

    /// Euler's equations: the change of the spin per second under a torque per kilogram,
    /// in N·m/kg. C++: `RigidBody::EulerInv_full`.
    pub fn angular_acceleration(&self, torque: DVec3, spin: DVec3) -> DVec3 {
        (torque - self.angular_momentum(spin).cross(spin)) / self.inertia
    }
}
// ANCHOR_END: body

impl RigidBody {
    // ANCHOR: tide
    /// The torque per kilogram with which a planet turns the ship, and the loss of spin
    /// that goes with it. `planet` is the way to its center, along the ship's axes.
    /// C++: `RigidBody::GetTorque`.
    // DIVERGES: the original limits the loss for the sake of its integrators, in two
    // places and in two ways, one of which mixes up seconds and their inverse. No ship
    // reaches it.
    pub fn tide(&self, planet: DVec3, mu: f64, spin: DVec3) -> DVec3 {
        let down = planet.normalize();
        let strength = 3.0 * mu / planet.length().powi(3);
        let twist = (self.inertia * down).cross(down);
        (twist - self.angular_momentum(spin) * self.damping) * strength
    }
    // ANCHOR_END: tide
}

// ANCHOR: motion
/// The change of a [`Turning`] per second.
#[derive(Clone, Copy, Debug)]
pub struct TurnRate {
    /// The change of the attitude. It is not an attitude itself.
    pub attitude: DQuat,
    /// The change of the spin, in rad/s².
    pub acceleration: DVec3,
}

impl RigidBody {
    /// How a turn goes on under a torque per kilogram.
    pub fn rate(&self, turning: Turning, torque: DVec3) -> TurnRate {
        TurnRate {
            attitude: change(turning.attitude, turning.spin),
            acceleration: self.angular_acceleration(torque, turning.spin),
        }
    }
}

impl Motion for Turning {
    type Rate = TurnRate;

    // DIVERGES: the original turns the attitude by one small angle after the other and
    // makes it a unit again each time. The order in which it does so costs all of its
    // methods their high order.
    fn moved(self, rate: TurnRate, time: f64) -> Self {
        Self {
            attitude: self.attitude + rate.attitude * time,
            spin: self.spin + rate.acceleration * time,
        }
    }
}
// ANCHOR_END: motion

impl Turning {
    /// How a ship turns that stands on a body and points to `standing` in the axes of the
    /// body.
    pub fn carried(standing: DQuat, spin: &Spin, date: f64) -> Self {
        Self {
            attitude: spin.attitude_at(date) * standing,
            // The ground turns once a day, and the ship with it.
            spin: standing.inverse() * DVec3::Y * spin.rate(),
        }
    }

    /// The same with an attitude of length one. Sums make it a little longer or shorter.
    fn normalized(self) -> Self {
        Self {
            attitude: self.attitude.normalize(),
            ..self
        }
    }
}

// ANCHOR: kicked
impl Kicked for Turning {
    fn drifted(self, time: f64) -> Self {
        Self {
            attitude: self.attitude * turn(self.spin * time),
            ..self
        }
    }

    fn kicked(self, rate: TurnRate, time: f64) -> Self {
        Self {
            spin: self.spin + rate.acceleration * time,
            ..self
        }
    }
}
// ANCHOR_END: kicked

// ANCHOR: pair
/// Two motions at once are a motion, too.
impl<A: Motion, B: Motion> Motion for (A, B) {
    type Rate = (A::Rate, B::Rate);

    fn moved(self, rate: Self::Rate, time: f64) -> Self {
        (self.0.moved(rate.0, time), self.1.moved(rate.1, time))
    }
}
// ANCHOR_END: pair

impl<A: Kicked, B: Kicked> Kicked for (A, B) {
    fn drifted(self, time: f64) -> Self {
        (self.0.drifted(time), self.1.drifted(time))
    }

    fn kicked(self, rate: Self::Rate, time: f64) -> Self {
        (self.0.kicked(rate.0, time), self.1.kicked(rate.1, time))
    }
}

// ANCHOR: spun
/// The widest turn, in radians, that one part of a step may cover.
const WIDEST: f64 = std::f64::consts::PI / 9.0;
/// The largest number of parts into which a step is divided.
const MOST_PARTS: f64 = 1000.0;

/// A method and a number of parts for a step in which a ship turns by `turn` radians.
/// `None` if it turns so often that nobody can see how it points.
// DIVERGES: the original never takes more than ten parts. At a high time warp a fast
// tumble gets out of hand there.
fn plan(step: f64, turn: f64) -> Option<Plan> {
    let needed = (turn / WIDEST).ceil();
    let plan = Plan::choose(step, turn);
    (needed <= MOST_PARTS).then(|| Plan {
        substeps: plan.substeps.max(needed as u32),
        ..plan
    })
}

impl RigidBody {
    /// The turn of a ship that is left alone, after some time. If it turns more than
    /// fifty times in between, it stays as it is.
    pub fn spun(&self, turning: Turning, time: f64) -> Turning {
        let Some(Plan { method, substeps }) = plan(time, turning.spin.length() * time)
        else {
            return turning;
        };
        let part = time / f64::from(substeps);
        (0..substeps).fold(turning, |turning, _| {
            let rate = |_, turning| self.rate(turning, DVec3::ZERO);
            method.step(turning, part, rate).normalized()
        })
    }
}
// ANCHOR_END: spun

// ANCHOR: load
/// Forces that depend on where a ship is and on how it moves, such as those of the air.
pub trait Load {
    /// The force and the torque per kilogram along the ship's axes, `time` seconds
    /// after the beginning of the step. The state is seen from the body around which
    /// the ship flies.
    fn at(&self, time: f64, course: StateVector, turning: Turning) -> [DVec3; 2];

    /// The longest part of a step, in seconds, in which the integrators can follow these
    /// forces at the moment.
    fn longest_part(&self, time: f64, course: StateVector, turning: Turning) -> f64;

    /// Where a ship that touches the ground is at another moment of the step, if it
    /// stands still from now on. `None` if it does not touch the ground.
    fn resting(
        &self,
        _now_and_then: [f64; 2],
        _course: StateVector,
        _turning: Turning,
    ) -> Option<(StateVector, Turning)> {
        None
    }
}
// ANCHOR_END: load

// ANCHOR: craft
/// What decides how a ship moves during a step, besides the bodies around it.
#[derive(Clone, Copy)]
pub struct Craft<'a> {
    /// The ship itself.
    pub body: RigidBody,
    /// The push of its engines per kilogram, along its own axes, in N/kg.
    /// C++: `Flin_add`.
    pub push: DVec3,
    /// The torque of its engines per kilogram, in N·m/kg. C++: `Amom_add`.
    pub torque: DVec3,
    /// Whether planets turn it. C++: `RigidBody::bDistmass`.
    pub tides: bool,
    /// What the air and the ground do to it.
    // DIVERGES: the original computes the force of the air once per step, at its
    // beginning.
    pub load: Option<&'a dyn Load>,
}

impl Craft<'_> {
    /// Whether nothing but gravity moves it, as if it were a point.
    fn is_adrift(&self) -> bool {
        self.push == DVec3::ZERO && self.torque == DVec3::ZERO && self.load.is_none()
    }

    /// Force and torque per kilogram of the engines and of everything outside.
    fn pushed(&self, time: f64, course: StateVector, turning: Turning) -> [DVec3; 2] {
        let [force, torque] = self
            .load
            .map_or([DVec3::ZERO; 2], |load| load.at(time, course, turning));
        [self.push + force, self.torque + torque]
    }
}
// ANCHOR_END: craft

impl Flight {
    // ANCHOR: craft_step
    /// The flight and the turn of a ship at the end of the step.
    /// C++: `RigidBody::Update`.
    pub fn after_with(
        self,
        turning: Turning,
        craft: &Craft,
        field: &Field,
        long_steps: LongSteps,
    ) -> (Self, Turning) {
        /// For a longer part of a revolution, the torque of a planet is left out.
        const LONGEST_TIDE: f64 = 0.1;
        /// Thirty parts per revolution keep the error of a long burn small.
        const PARTS_PER_REVOLUTION: f64 = 30.0;

        let step = field.step;
        let part = self.part_of_revolution(step);
        let tides = craft.tides && part <= LONGEST_TIDE;
        if craft.is_adrift() && (!tides || self.is_long(field)) {
            // Nothing connects the way with the turn.
            let flight = self.after_any(field, long_steps);
            return (flight, craft.body.spun(turning, step));
        }
        let Some(Plan { method, substeps }) = plan(step, turning.spin.length() * step)
        else {
            // It turns so fast that its push goes everywhere, and that means nowhere.
            let spin = turning.spin + craft.torque / craft.body.inertia * step;
            let flight = self.after_any(field, long_steps);
            return (flight, Turning { spin, ..turning });
        };
        let needed = (part * PARTS_PER_REVOLUTION).ceil().min(MOST_PARTS);
        let substeps = substeps.max(needed as u32);
        let part = step / f64::from(substeps);
        let mu = field.bodies[self.center].mu;
        let start = (self.state, turning);
        let (state, turning) = (0..substeps).fold(start, |state, number| {
            let begin = f64::from(number) * part;
            let rate = |time, (course, turning): (StateVector, Turning)| {
                let attitude = turning.attitude.normalize();
                let time = begin + time;
                let pull = field.acceleration(self.center, time, course.position);
                let planet = attitude.inverse() * -course.position;
                let tide = if tides {
                    craft.body.tide(planet, mu, turning.spin)
                } else {
                    DVec3::ZERO
                };
                let aligned = Turning {
                    attitude,
                    ..turning
                };
                let [push, torque] = craft.pushed(time, course, aligned);
                let fall = Rate {
                    velocity: course.velocity,
                    acceleration: pull + attitude * push,
                };
                (fall, craft.body.rate(turning, torque + tide))
            };
            match craft.load {
                Some(load) => follow(load, state, [begin, part], method, rate),
                None => step_of(method, state, part, rate),
            }
        });
        (Self { state, ..self }, turning)
    }
    // ANCHOR_END: craft_step
}

/// A ship that moves and turns.
type Moving = (StateVector, Turning);
type MovingRate = (Rate, TurnRate);

/// One step of a method, with an attitude of length one at the end.
fn step_of(
    method: Method,
    state: Moving,
    part: f64,
    rate: impl Fn(f64, Moving) -> MovingRate,
) -> Moving {
    let (course, turning) = method.step(state, part, rate);
    (course, turning.normalized())
}

// ANCHOR: follow
/// The same step in as many pieces as a load needs. After each piece it is asked again,
/// because a ship may fall into thick air, or touch the ground.
fn follow(
    load: &dyn Load,
    start: Moving,
    [begin, length]: [f64; 2],
    method: Method,
    rate: impl Fn(f64, Moving) -> MovingRate,
) -> Moving {
    /// The most pieces of a step. With a higher time warp, no method can follow a wing.
    const MOST_PIECES: u32 = 4000;
    // Fast oscillations grow in the method of second order.
    let method = match method {
        Method::Rk2 => Method::Rk4,
        other => other,
    };
    let mut state = start;
    let mut done = 0.0;
    for _ in 0..MOST_PIECES {
        let (course, turning) = state;
        let rest = length - done;
        let longest = load.longest_part(begin + done, course, turning);
        // Whoever hits the ground turns faster than at the beginning of the step.
        let longest = longest.min(WIDEST / turning.spin.length());
        // The last pieces are equal, so that none is too short.
        let piece = rest / (rest / longest).ceil().max(1.0);
        state = step_of(method, state, piece, |time, state| rate(done + time, state));
        done += piece;
        if done >= length * (1.0 - 1e-12) {
            return state;
        }
    }
    // On the ground it stops.
    let (course, turning) = state;
    let rest = [begin + done, begin + length];
    if let Some(state) = load.resting(rest, course, turning) {
        return state;
    }
    // In the air it flies on as an arrow would: it points where it pointed, and does not
    // turn.
    let still = |(course, turning): Moving| {
        let spin = DVec3::ZERO;
        (course, Turning { spin, ..turning })
    };
    let piece = ((length - done) / f64::from(MOST_PIECES)).max(0.0);
    (0..MOST_PIECES).fold(still(state), |state, number| {
        let time = done + f64::from(number) * piece;
        step_of(method, state, piece, |after, state| {
            let (fall, _) = rate(time + after, state);
            let attitude = DQuat::from_xyzw(0.0, 0.0, 0.0, 0.0);
            let acceleration = DVec3::ZERO;
            (
                fall,
                TurnRate {
                    attitude,
                    acceleration,
                },
            )
        })
    })
}
// ANCHOR_END: follow

#[cfg(test)]
mod tests {
    use std::f64::consts::TAU;

    use orbiter_golden::{Value, assert_near, cases, number, numbers, section};

    use super::*;
    use crate::flight::Attractor;
    use crate::frames::attitude;

    /// A Delta-glider.
    const GLIDER: RigidBody = RigidBody {
        inertia: DVec3::new(15.5, 22.1, 7.7),
        damping: 0.0,
    };

    fn vector(value: &Value) -> DVec3 {
        numbers::<3>(value).into()
    }

    // ANCHOR: test_euler
    #[test]
    fn a_torque_changes_the_spin_as_in_the_original() {
        for case in cases(&section("dynamics", "euler")) {
            let body = RigidBody {
                inertia: vector(&case["pmi"]),
                damping: 0.0,
            };
            let spin = vector(&case["omega"]);
            let ours = body.angular_acceleration(vector(&case["tau"]), spin);
            assert_near(ours, numbers(&case["inv_full"]), 1e-14);
            // The other way: which torque does this change need?
            let change = vector(&case["omegadot"]);
            let torque =
                change * body.inertia + body.angular_momentum(spin).cross(spin);
            assert_near(torque, numbers(&case["full"]), 1e-14);
        }
    }
    // ANCHOR_END: test_euler

    /// The turn as the original computes it: one small nudge after the other.
    #[derive(Clone, Copy)]
    struct Nudged(Turning);

    /// The spin at a stage, and its change.
    #[derive(Clone, Copy)]
    struct Nudge {
        spin: DVec3,
        acceleration: DVec3,
    }

    impl Motion for Nudged {
        type Rate = Nudge;

        fn moved(self, rate: Nudge, time: f64) -> Self {
            let attitude = self.0.attitude;
            Self(Turning {
                attitude: (attitude + change(attitude, rate.spin * time)).normalize(),
                spin: self.0.spin + rate.acceleration * time,
            })
        }
    }

    impl Kicked for Nudged {
        fn drifted(self, time: f64) -> Self {
            let nudge = Nudge {
                spin: self.0.spin,
                acceleration: DVec3::ZERO,
            };
            self.moved(nudge, time)
        }

        fn kicked(self, rate: Nudge, time: f64) -> Self {
            Self(self.0.kicked(
                TurnRate {
                    attitude: DQuat::IDENTITY,
                    acceleration: rate.acceleration,
                },
                time,
            ))
        }
    }

    const ORIGINALS: [(&str, Method); 10] = [
        ("RK2", Method::Rk2),
        ("RK4", Method::Rk4),
        ("RK5", Method::Rk5),
        ("RK6", Method::Rk6),
        ("RK7", Method::Rk7),
        ("RK8", Method::Rk8),
        ("SY2", Method::Sy2),
        ("SY4", Method::Sy4),
        ("SY6", Method::Sy6),
        ("SY8", Method::Sy8),
    ];

    /// A ship of the golden files at its start.
    fn golden_start(case: &Value) -> (RigidBody, f64, StateVector, Turning) {
        let body = RigidBody {
            inertia: vector(&case["pmi"]),
            damping: number(&case["tidaldamp"]),
        };
        let course = StateVector {
            position: vector(&case["pos0"]),
            velocity: vector(&case["vel0"]),
        };
        let turning = Turning {
            attitude: attitude(vector(&case["rot0"])),
            spin: vector(&case["omega0"]),
        };
        (body, number(&case["mu"]), course, turning)
    }

    fn golden_attitude(case: &Value) -> DQuat {
        DQuat::from_array(numbers(&case["q"])).conjugate()
    }

    #[test]
    fn with_its_nudges_the_methods_are_the_originals() {
        for case in cases(&section("dynamics", "linang")) {
            let name = case["method"].as_str().expect("a name");
            let (_, method) = ORIGINALS.into_iter().find(|(n, _)| *n == name).unwrap();
            let (body, mu, course, turning) = golden_start(case);
            let parts = number(&case["nsub"]);
            let part = number(&case["simdt"]) / parts;
            let rate = |_, (course, Nudged(turning)): (StateVector, Nudged)| {
                let planet = turning.attitude.inverse() * -course.position;
                let torque = body.tide(planet, mu, turning.spin);
                let fall = Rate {
                    velocity: course.velocity,
                    acceleration: crate::gravity::pull(-course.position, mu),
                };
                let nudge = Nudge {
                    spin: turning.spin,
                    acceleration: body.angular_acceleration(torque, turning.spin),
                };
                (fall, nudge)
            };
            let mut state = (course, Nudged(turning));
            for golden in cases(&case["states"]) {
                for _ in 0..5 * parts as u32 {
                    state = method.step(state, part, rate);
                }
                let (course, Nudged(turning)) = state;
                assert_near(course.position, numbers(&golden["pos"]), 1e-13);
                // The two simplest methods add up their nudges before they turn the ship.
                let limit = match method {
                    Method::Rk2 => 1e-6,
                    Method::Rk4 => 1e-3,
                    _ => 1e-14,
                };
                let error = (turning.attitude - golden_attitude(golden)).length();
                assert!(error < limit, "{name}: {error:e}");
                let error = (turning.spin - vector(&golden["omega"])).length();
                assert!(error < limit, "{name}: {error:e}");
            }
        }
    }

    /// The change per second of a free glider that is nudged.
    fn nudge(_: f64, Nudged(turning): Nudged) -> Nudge {
        Nudge {
            spin: turning.spin,
            acceleration: GLIDER.angular_acceleration(DVec3::ZERO, turning.spin),
        }
    }

    // ANCHOR: test_order
    #[test]
    fn a_turn_keeps_the_order_of_its_method() {
        const TIME: f64 = 20.0;
        let start = Turning {
            attitude: DQuat::IDENTITY,
            spin: DVec3::new(0.4, 0.3, -0.2),
        };
        let end = |method: Method, steps: u32| {
            let part = TIME / f64::from(steps);
            let rate = |_, turning| GLIDER.rate(turning, DVec3::ZERO);
            (0..steps).fold(start, |now, _| method.step(now, part, rate).normalized())
        };
        // Half the step makes the error 2^order times smaller.
        let truth = end(Method::Rk8, 2000).attitude;
        let order = |error: &dyn Fn(u32) -> DQuat, steps| {
            let [wide, narrow] =
                [steps, 2 * steps].map(|n| (error(n) - truth).length());
            (wide / narrow).log2()
        };
        for (method, expected, steps) in [
            (Method::Rk2, 2.0, 400),
            (Method::Rk4, 4.0, 100),
            (Method::Rk5, 5.0, 100),
            (Method::Rk6, 6.0, 40),
            (Method::Rk7, 7.0, 40),
            (Method::Rk8, 8.0, 30),
        ] {
            let measured = order(&|steps| end(method, steps).attitude, steps);
            assert!((measured - expected).abs() < 0.5, "{method:?}: {measured}");
        }
        // The best method with the nudges of the original.
        let nudged = |steps: u32| {
            let part = TIME / f64::from(steps);
            let step = |now, _| Method::Rk8.step(now, part, nudge);
            (0..steps).fold(Nudged(start), step).0.attitude
        };
        let measured = order(&nudged, 400);
        assert!((measured - 2.0).abs() < 0.1, "nudged: {measured}");
    }
    // ANCHOR_END: test_order

    // ANCHOR: test_free
    #[test]
    fn a_free_ship_keeps_its_energy_and_its_angular_momentum() {
        let start = Turning {
            attitude: attitude(DVec3::new(0.3, -1.0, 0.2)),
            spin: DVec3::new(10.0, 0.1, 0.0) * TAU / 360.0,
        };
        let outside =
            |turning: Turning| turning.attitude * GLIDER.angular_momentum(turning.spin);
        // An hour in steps of a frame, of a second, and of ten minutes.
        for (step, limit) in [(0.02, 2e-4), (1.0, 1e-7), (600.0, 1e-6)] {
            let steps = (3600.0 / step) as u32;
            let end = (0..steps).fold(start, |now, _| GLIDER.spun(now, step));
            let energy = GLIDER.energy(end.spin) / GLIDER.energy(start.spin);
            assert!((energy - 1.0).abs() < limit, "{step} s: energy {energy}");
            let change = outside(end) - outside(start);
            let change = change.length() / outside(start).length();
            assert!(change < limit, "{step} s: momentum {change:e}");
        }
    }
    // ANCHOR_END: test_free

    fn earth(step: f64) -> Field {
        let still = Attractor {
            mu: 3.986e14,
            ends: [StateVector::default(); 2],
            lumps: None,
        };
        Field {
            step,
            bodies: vec![still],
            ..Field::default()
        }
    }

    fn low_orbit() -> Flight {
        Flight {
            center: 0,
            state: StateVector {
                position: DVec3::X * 7e6,
                velocity: DVec3::Z * (3.986e14f64 / 7e6).sqrt(),
            },
        }
    }

    const ADRIFT: Craft = Craft {
        body: GLIDER,
        push: DVec3::ZERO,
        torque: DVec3::ZERO,
        tides: false,
        load: None,
    };

    #[test]
    fn without_a_push_the_way_is_that_of_a_point() {
        let turning = Turning {
            attitude: DQuat::IDENTITY,
            spin: DVec3::Y,
        };
        for step in [0.02, 5.0, 900.0] {
            let field = earth(step);
            let alone = low_orbit().after_any(&field, LongSteps::Ellipse);
            let (flight, after) =
                low_orbit().after_with(turning, &ADRIFT, &field, LongSteps::Ellipse);
            assert_eq!(flight, alone);
            assert_eq!(after, GLIDER.spun(turning, step));
        }
    }

    // ANCHOR: test_push
    #[test]
    fn a_ship_that_turns_while_it_pushes_goes_in_a_circle() {
        // There is a planet, but it does not pull. The ship turns once in ten seconds.
        let spin = DVec3::Y * TAU / 10.0;
        let turning = Turning {
            attitude: DQuat::IDENTITY,
            spin,
        };
        let craft = Craft {
            push: DVec3::Z * 5.0,
            ..ADRIFT
        };
        let away = Flight {
            center: 0,
            state: StateVector {
                position: DVec3::X * 1e7,
                velocity: DVec3::ZERO,
            },
        };
        for step in [0.02, 0.5, 10.0] {
            let mut field = earth(step);
            field.bodies[0].mu = 0.0;
            let steps = (10.0 / step) as u32;
            let (end, _) = (0..steps).fold((away, turning), |(flight, turning), _| {
                flight.after_with(turning, &craft, &field, LongSteps::Ellipse)
            });
            // After a full turn it has no speed, but it is somewhere else.
            let speed = end.state.velocity.length();
            assert!(speed < 1e-4, "{step} s: {speed:e}");
            let away = end.state.position - away.state.position;
            // The first half of the turn pushes it to the left, and the second only
            // stops it.
            let expected = -DVec3::X * 5.0 / spin.y * 10.0;
            assert!(away.distance(expected) < 1e-4, "{step} s: {away}");
        }
    }
    // ANCHOR_END: test_push

    #[test]
    fn a_long_ship_swings_about_the_vertical() {
        // The long axis, z, is a little off the vertical, and turns once per revolution.
        let station = RigidBody {
            inertia: DVec3::new(500.0, 500.0, 100.0),
            damping: 0.0,
        };
        let flight = low_orbit();
        let rate = flight.state.velocity.length() / 7e6;
        // The planet is in the direction -x.
        let down = turn(DVec3::Y * std::f64::consts::FRAC_PI_2);
        assert!((down * DVec3::Z).distance(-DVec3::X) < 1e-12);
        let start = Turning {
            attitude: down * turn(DVec3::Y * 0.05),
            spin: DVec3::Y * rate,
        };
        let craft = Craft {
            body: station,
            tides: true,
            ..ADRIFT
        };
        let angle = |flight: Flight, turning: Turning| {
            let nose = turning.attitude * DVec3::Z;
            let down = -flight.state.position.normalize();
            nose.cross(down).y.asin()
        };
        // The period of a small swing follows from Euler's equations.
        let swing = TAU / (rate * (3.0 * (500.0 - 100.0) / 500.0f64).sqrt());
        let quarter = earth(swing / 400.0);
        let mut state = (flight, start);
        let begin = angle(flight, start);
        assert!((begin.abs() - 0.05).abs() < 1e-9);
        for _ in 0..100 {
            state = state
                .0
                .after_with(state.1, &craft, &quarter, LongSteps::Integrate);
        }
        assert!(angle(state.0, state.1).abs() < 1e-3);
        for _ in 0..100 {
            state = state
                .0
                .after_with(state.1, &craft, &quarter, LongSteps::Integrate);
        }
        assert!((angle(state.0, state.1) + begin).abs() < 1e-3);
    }
}
