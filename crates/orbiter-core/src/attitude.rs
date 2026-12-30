//! How a ship points, in numbers for the computer and in angles for people.
//!
//! Port of: Src/Orbiter/Vecmat.cpp, Src/Orbiter/Util.h, Src/Orbiter/Vesselbase.cpp
//! Not ported: the attitude as a matrix, which the original keeps beside the
//!   quaternion; what the ship measures near the ground (`SurfParam`), except for the
//!   angles
//!
//! An attitude is a [`DQuat`] that takes a direction from the ship's axes (x to the
//! right, y up, z forward) to those of the frame around it. New turns come from
//! [`turn`], which has the original's signs.

use std::f64::consts::TAU;

use glam::{DQuat, DVec3, EulerRot};

use crate::frames::turn;

// ANCHOR: change
/// The change of an attitude per second, if the ship turns with `spin`, in radians per
/// second about its own axes.
///
/// The result is not a turn. It is four numbers that belong to a sum: the attitude after a
/// short time is `(attitude + change(attitude, spin) * time).normalize()`.
pub fn change(attitude: DQuat, spin: DVec3) -> DQuat {
    let DVec3 { x, y, z } = -spin / 2.0;
    attitude * DQuat::from_xyzw(x, y, z, 0.0)
}
// ANCHOR_END: change

// ANCHOR: angles
/// The three angles, in radians, with which a scenario describes an attitude. The way
/// back is [`frames::attitude`](crate::frames::attitude). C++: `EulerAngles`.
///
/// If y is a quarter turn, x and z mean the same, and only their sum or their difference is
/// right.
pub fn angles(attitude: DQuat) -> DVec3 {
    let (x, y, z) = attitude.to_euler(EulerRot::XYZ);
    -DVec3::new(x, y, z)
}
// ANCHOR_END: angles

// ANCHOR: leveled
/// How a ship points as seen from the ground below: the angles on its instruments, in
/// radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Leveled {
    /// Where the nose points, from north to east, at least 0 and less than a full turn.
    /// C++: `SurfParam::dir`.
    pub heading: f64,
    /// How far the nose is above the horizon.
    pub pitch: f64,
    /// How far the left wing is below the right one.
    pub bank: f64,
}

impl From<Leveled> for DQuat {
    /// The attitude in the frame of the horizon: x to the east, y up, z to the north.
    fn from(angles: Leveled) -> Self {
        turn(-DVec3::Y * angles.heading)
            * turn(DVec3::X * angles.pitch)
            * turn(-DVec3::Z * angles.bank)
    }
}

impl From<DQuat> for Leveled {
    /// Reads the angles of an attitude in the frame of the horizon.
    /// C++: `SurfParam::Set`.
    fn from(attitude: DQuat) -> Self {
        /// Nearer to the vertical than this, the nose has no heading. The belly or the
        /// back, which are level then, have it.
        const VERTICAL: f64 = 1e-6;
        let [belly, forward] = [-DVec3::Y, DVec3::Z].map(|axis| attitude * axis);
        // The vertical in the axes of the ship.
        let up = attitude.inverse() * DVec3::Y;
        let is_vertical = forward.x.hypot(forward.z) < VERTICAL;
        let (along, bank) = if is_vertical {
            // DIVERGES: the original takes the belly also when the nose points down, and is
            // wrong by half a turn. It computes a bank even closer to the vertical.
            (belly * forward.y.signum(), 0.0)
        } else {
            (forward, up.x.atan2(up.y))
        };
        Self {
            heading: along.x.atan2(along.z).rem_euclid(TAU),
            pitch: up.z.clamp(-1.0, 1.0).asin(),
            bank,
        }
    }
}
// ANCHOR_END: leveled

#[cfg(test)]
mod tests {
    use std::f64::consts::{FRAC_PI_2, PI};

    use orbiter_golden::{Value, cases, number, numbers, section};

    use super::*;
    use crate::frames::attitude;

    #[track_caller]
    fn assert_angles(read: Leveled, expected: Leveled, limit: f64) {
        let turns = (read.heading - expected.heading) / TAU;
        let errors = [
            (turns - turns.round()) * TAU,
            read.pitch - expected.pitch,
            read.bank - expected.bank,
        ];
        let is_near = errors.iter().all(|error| error.abs() <= limit);
        assert!(is_near, "read {read:?}, expected {expected:?}");
    }

    /// The original's quaternion of a turn is the conjugate of `glam`'s.
    fn quaternion(value: &Value) -> DQuat {
        DQuat::from_array(numbers(value)).conjugate()
    }

    // ANCHOR: test_change
    #[test]
    fn a_small_change_is_the_originals() {
        for case in cases(&section("math", "quaternion")) {
            let start = quaternion(&case["qa"]);
            let angle = DVec3::from(numbers::<3>(&case["omega"]));
            let sum = start + change(start, angle);
            for (ours, golden) in [(sum, "rot"), (sum.normalize(), "rotate")] {
                let difference = ours - quaternion(&case[golden]);
                assert!(difference.length() < 1e-15, "{golden}: {difference}");
            }
        }
    }
    // ANCHOR_END: test_change

    #[test]
    fn a_change_leads_to_a_turn() {
        let start = attitude(DVec3::new(0.4, -0.2, 1.1));
        let spin = DVec3::new(0.3, -0.8, 0.5);
        let end = start * turn(spin);
        let steps = 100_000;
        let sum = (0..steps).fold(start, |now, _| {
            (now + change(now, spin / f64::from(steps))).normalize()
        });
        assert!(sum.angle_between(end) < 1e-10);
        assert!((sum.dot(end).abs() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn three_angles_go_there_and_back() {
        for case in cases(&section("math", "matrix")) {
            let there = attitude(numbers::<3>(&case["rot"]).into());
            let back = attitude(angles(there));
            assert!(there.dot(back).abs() > 1.0 - 1e-14);
            assert!(angles(there).y.abs() <= FRAC_PI_2);
        }
    }

    #[test]
    fn a_pilot_reads_the_angles_that_were_set() {
        for heading in [0.0, 1.0, 3.0, 6.0] {
            for pitch in [-1.5, -0.2, 0.0, 0.7, 1.5] {
                for bank in [-3.0, -1.0, 0.0, 0.5, 2.0] {
                    let set = Leveled {
                        heading,
                        pitch,
                        bank,
                    };
                    assert_angles(DQuat::from(set).into(), set, 1e-13);
                }
            }
        }
    }

    // ANCHOR: test_leveled
    #[test]
    fn every_angle_has_its_sense() {
        let read = |attitude: DQuat| Leveled::from(attitude);
        // With wings level and the nose to the north, up is up and east is on the right.
        assert_eq!(read(DQuat::IDENTITY), Leveled::default());
        assert!(read(turn(DVec3::X * 0.1)).pitch > 0.0);
        // A positive turn about y takes the nose to the left, to the west.
        assert!(read(turn(DVec3::Y * 0.1)).heading > PI);
        // A positive turn about z lowers the right wing.
        assert!(read(turn(DVec3::Z * 0.1)).bank < 0.0);
    }
    // ANCHOR_END: test_leveled

    #[test]
    fn a_vertical_nose_still_has_a_heading() {
        // From level flight to the east, straight up and straight down.
        for pitch in [FRAC_PI_2, -FRAC_PI_2] {
            let east = Leveled {
                heading: FRAC_PI_2,
                pitch,
                bank: 0.0,
            };
            assert_angles(DQuat::from(east).into(), east, 1e-7);
        }
    }

    #[test]
    fn interpolation_is_the_originals() {
        for case in cases(&section("math", "quaternion")) {
            let [a, b] = ["qa", "qb"].map(|key| quaternion(&case[key]).normalize());
            let ours = a.slerp(b, number(&case["u"]));
            let golden = quaternion(&case["interp"]);
            assert!(ours.dot(golden).abs() > 1.0 - 1e-11);
        }
    }
}
