//! Autopilots: how strongly the thrusters have to work so that a ship stops turning, points
//! to somewhere, lies level, or keeps its altitude.
//!
//! Port of: Src/Orbiter/Vessel.cpp

use glam::DVec3;

use crate::gravity::StateVector;

// ANCHOR: steering
/// What the small thrusters can do with a ship during one step.
///
/// All answers are three levels from -1 to 1, one for each axis: nose up, nose to the left,
/// and right wing down. A negative level is the other way round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Steering {
    /// How hard the ship is to turn about its axes, in kg·m².
    pub inertia: DVec3,
    /// The strongest torques up, to the left and to the right wing, in N·m.
    pub plus: DVec3,
    /// The strongest torques the other way round.
    pub minus: DVec3,
    /// The length of the step, in seconds.
    pub step: f64,
}

impl Steering {
    /// The levels that make a torque. Thrusters that do not exist get none.
    // DIVERGES: we divide by the torque of the thrusters that fire. The original often
    // takes the opposite ones. In all its ships, both are equally strong.
    fn levels(&self, torque: DVec3) -> DVec3 {
        let strongest = DVec3::select(torque.cmpge(DVec3::ZERO), self.plus, self.minus);
        let levels = torque / strongest;
        DVec3::select(strongest.cmpgt(DVec3::ZERO), levels, DVec3::ZERO)
    }

    /// The levels for a certain spin at the end of the step, in radians per second.
    fn reach(&self, spin: DVec3, wanted: DVec3) -> DVec3 {
        self.levels((wanted - spin) * self.inertia / self.step)
    }
}
// ANCHOR_END: steering

// ANCHOR: stop
impl Steering {
    /// Stops the turn. C++: `NAVMODE_KILLROT`.
    pub fn stop(&self, spin: DVec3) -> DVec3 {
        /// How many steps a soft end takes, roughly.
        const SOFT: f64 = 10.0;
        // DIVERGES: this second term has the wrong sign in the original.
        let torque =
            -spin * self.inertia / self.step + (self.inertia * spin).cross(spin);
        (self.levels(torque) / SOFT).clamp(DVec3::NEG_ONE, DVec3::ONE)
    }
}
// ANCHOR_END: stop

// ANCHOR: direction
/// A direction that belongs to an orbit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Forward along the path.
    Prograde,
    /// Backward along the path.
    Retrograde,
    /// At a right angle to the orbit, to the side from which it runs against the clock.
    Normal,
    /// To the other side of the orbit.
    Antinormal,
}

impl Direction {
    /// The direction for a ship with a place and a velocity as seen from its planet. The
    /// frame is left-handed.
    pub fn of(self, StateVector { position, velocity }: StateVector) -> DVec3 {
        let direction = match self {
            Self::Prograde => velocity,
            Self::Retrograde => -velocity,
            Self::Normal => velocity.cross(position),
            Self::Antinormal => position.cross(velocity),
        };
        direction.normalize_or_zero()
    }

    /// Whether the planet has to be on the right or on the left of the ship.
    fn side(self) -> f64 {
        match self {
            Self::Prograde | Self::Normal => -1.0,
            Self::Retrograde | Self::Antinormal => 1.0,
        }
    }
}
// ANCHOR_END: direction

// ANCHOR: toward
impl Steering {
    /// Turns the nose to a direction of an orbit, and the wings to the planet below and the
    /// sky above. `course` is how the ship flies, along its own axes.
    /// C++: `NAVMODE_PROGRADE` and the three after it.
    // DIVERGES: a thruster that belongs to two groups gets the sum of both levels from
    // us. In the original the last axis wins, and pitch and bank of a ShuttlePB disturb
    // each other.
    pub fn toward(
        &self,
        direction: Direction,
        course: StateVector,
        spin: DVec3,
    ) -> DVec3 {
        /// The strongest level.
        const GENTLE: DVec3 = DVec3::splat(0.4);
        let goal = direction.of(course);
        let up = course.position.normalize_or_zero();
        let angles = DVec3::new(
            goal.y.clamp(-1.0, 1.0).asin(),
            -goal.x.atan2(goal.z),
            up.y.clamp(-1.0, 1.0).asin() * direction.side(),
        );
        self.reach(spin, angles.map(|angle| self.rate(angle)))
            .clamp(-GENTLE, GENTLE)
    }

    /// How fast to turn, if an angle is left: a quarter of it per second, but not more than
    /// 5 degrees per second. Both are in radians.
    fn rate(&self, angle: f64) -> f64 {
        const FASTEST: f64 = 5.0_f64.to_radians();
        const SLOW_BELOW: f64 = 20.0_f64.to_radians();
        let rate = (FASTEST / SLOW_BELOW * angle).clamp(-FASTEST, FASTEST);
        // DIVERGES: at a high time warp the original turns too far in every step. This ship
        // turns by half of the angle at most.
        let half = angle.abs() / (2.0 * self.step);
        rate.clamp(-half, half)
    }
}
// ANCHOR_END: toward

// ANCHOR: level
impl Steering {
    /// Turns the ship so that nose and wings are level. `up` is the vertical along the
    /// ship's axes, with length 1. The ship can still turn like a compass.
    /// C++: `NAVMODE_HLEVEL`.
    pub fn level(&self, up: DVec3, spin: DVec3) -> DVec3 {
        /// The part of the brakes that the approach needs.
        const CALM: f64 = 0.02;
        const STRONGEST: DVec3 = DVec3::splat(0.8);
        let angles = DVec3::new(-up.z.clamp(-1.0, 1.0).asin(), 0.0, up.x.atan2(up.y));
        let strongest = self.plus.min(self.minus) / self.inertia;
        let rates = DVec3::from_array(std::array::from_fn(|axis| {
            let angle = angles[axis];
            // From this rate, a part of the full torque stops the ship at the goal.
            let rate = (2.0 * CALM * strongest[axis] * angle.abs()).sqrt();
            // DIVERGES: the original trembles about the goal with long steps.
            rate.min(angle.abs() / (20.0 * self.step)).copysign(angle)
        }));
        let levels = self.reach(spin, rates) * 0.2;
        // Nobody asks for a compass direction.
        (levels * DVec3::new(1.0, 0.0, 1.0)).clamp(-STRONGEST, STRONGEST)
    }
}
// ANCHOR_END: level

// ANCHOR: hover
/// Keeps an altitude with the engines below the ship. C++: `Vessel::hoverhold`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hovering {
    /// The altitude above the mean radius, in meters.
    pub altitude: f64,
    /// How fast the ship climbed at the last step, in m/s.
    pub climb: f64,
}

/// How a ship rises or sinks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climbing {
    /// The altitude above the mean radius, in meters.
    pub altitude: f64,
    /// How fast it changes, in m/s.
    pub climb: f64,
    /// The strongest acceleration of the hover engines, in m/s².
    pub strongest: f64,
}

impl Hovering {
    /// How far to move the lever of the hover engines during a step, in seconds.
    /// C++: `Vessel::HoverHoldAltitude`.
    pub fn lever(&mut self, now: Climbing, step: f64) -> f64 {
        const FASTEST: f64 = 20.0;
        let acceleration = (now.climb - self.climb) / step;
        self.climb = now.climb;
        // A tenth of the way per second, and this speed after one second.
        let wanted = ((self.altitude - now.altitude) * 0.1).clamp(-FASTEST, FASTEST);
        let missing = (wanted - now.climb) - acceleration;
        // The lever needs a second from one end to the other.
        (missing / now.strongest).clamp(-step, step)
    }
}
// ANCHOR_END: hover

#[cfg(test)]
mod tests {
    use orbiter_golden::{
        Value, assert_close, assert_near, cases, number, numbers, section,
    };

    use super::*;

    fn vector(value: &Value) -> DVec3 {
        numbers(value).into()
    }

    /// Reads a ship of the original, and its spin.
    fn ship(case: &Value) -> (Steering, DVec3) {
        let torque = vector(&case["torque"]);
        let steering = Steering {
            inertia: vector(&case["inertia"]) * number(&case["mass"]),
            plus: torque,
            minus: torque,
            step: number(&case["step"]),
        };
        (steering, vector(&case["spin"]))
    }

    // ANCHOR: test_stop
    #[test]
    fn stops_as_the_original_does_but_with_the_other_sign() {
        let golden = section("vessel", "stop");
        for case in cases(&golden) {
            let (ship, spin) = ship(case);
            let ours = ship.stop(spin);
            let theirs = vector(&case["levels"]);
            // What the wrong sign makes, twice: once to undo it, and once to do it right.
            let gyroscopic = (ship.inertia * spin).cross(spin) / ship.plus / 10.0;
            for axis in 0..3 {
                if ours[axis].abs() < 1.0 && theirs[axis].abs() < 1.0 {
                    let difference = ours[axis] - theirs[axis];
                    assert!((difference - 2.0 * gyroscopic[axis]).abs() < 1e-14);
                }
            }
        }
    }
    // ANCHOR_END: test_stop

    // ANCHOR: test_toward
    #[test]
    fn turns_to_a_direction_as_the_original_does() {
        const DIRECTIONS: [Direction; 4] = [
            Direction::Prograde,
            Direction::Retrograde,
            Direction::Normal,
            Direction::Antinormal,
        ];
        let golden = section("vessel", "toward");
        for case in cases(&golden) {
            let (ship, spin) = ship(case);
            let course = StateVector {
                position: vector(&case["position"]),
                velocity: vector(&case["velocity"]),
            };
            let direction = DIRECTIONS[number(&case["direction"]) as usize];
            let levels = ship.toward(direction, course, spin);
            assert_near(levels, numbers(&case["levels"]), 1e-12);
        }
    }
    // ANCHOR_END: test_toward

    #[test]
    fn lies_level_as_the_original_does() {
        let golden = section("vessel", "level");
        let mut compared = 0;
        for case in cases(&golden) {
            let (ship, spin) = ship(case);
            let [pitch, bank] = ["pitch", "bank"].map(|key| number(&case[key]));
            let up = DVec3::new(
                bank.sin() * pitch.cos(),
                bank.cos() * pitch.cos(),
                pitch.sin(),
            );
            // Our limit for long steps is not in the original.
            let far = |angle: f64, axis: usize| {
                let strongest = ship.plus[axis] / ship.inertia[axis];
                angle.abs() > 16.0 * strongest * ship.step.powi(2)
            };
            if far(pitch, 0) && far(bank, 2) {
                let levels = ship.level(up, spin);
                assert_near(levels, numbers(&case["levels"]), 1e-12);
                compared += 1;
            }
        }
        assert!(compared >= 20, "only {compared} cases");
    }

    #[test]
    fn moves_the_lever_as_the_original_does() {
        let golden = section("vessel", "hover");
        for case in cases(&golden) {
            let get = |key: &str| number(&case[key]);
            let mut hovering = Hovering {
                altitude: get("wanted"),
                climb: get("before"),
            };
            let now = Climbing {
                altitude: get("altitude"),
                climb: get("climb"),
                strongest: get("strongest"),
            };
            assert_close(hovering.lever(now, get("step")), get("change"), 1e-10);
            assert_eq!(hovering.climb, now.climb);
        }
    }
}
