//! The arm of a Space Shuttle, and somebody who looks for the angles of its joints.

use orbiter_core::glam::DVec3;
use orbiter_core::ships::atlantis::{ARM, HAND, orbiter};
use orbiter_core::vessel::{Attachment, Design};

/// The joints of the folded arm.
pub const FOLDED: [f64; 6] = [0.5, 0.0, 0.0, 0.5, 0.5, 0.5];

// ANCHOR: hand
/// The hand of the arm for the states of its six joints, in the axes of the shuttle.
pub fn hand(joints: &[f64; 6]) -> Attachment {
    let Design {
        animations,
        attachments,
        ..
    } = orbiter();
    let mut states: Vec<_> = animations.list.iter().map(|one| one.start).collect();
    for (joint, state) in ARM.into_iter().zip(joints) {
        states[joint] = *state;
    }
    attachments[HAND].moved(&animations.changes(&states))
}
// ANCHOR_END: hand

/// What a search has found.
#[derive(Clone, Copy, Debug)]
pub struct Found {
    /// The states of the joints.
    pub joints: [f64; 6],
    /// How many times a joint was turned.
    pub tries: usize,
}

// ANCHOR: search
/// Finds the joints for a hand at this place, which it shall touch from above. Like
/// somebody at the controls: turn one joint a little. If that is better, leave it so.
///
/// If the hand looks aside by a radian, this counts like so many meters: `per_radian`.
pub fn search(goal: DVec3, per_radian: f64) -> Found {
    let error = |joints: &[f64; 6]| {
        let hand = hand(joints);
        let aside = hand.direction.distance(DVec3::NEG_Y);
        hand.place.distance(goal) + per_radian * aside
    };
    let mut joints = FOLDED;
    let mut step = 0.05;
    let mut tries = 0;
    while step > 1e-4 {
        let before = error(&joints);
        // The last joint only rolls the hand.
        for joint in 0..5 {
            for way in [step, -step] {
                let mut other = joints;
                other[joint] = (other[joint] + way).clamp(0.0, 1.0);
                tries += 1;
                if error(&other) < error(&joints) {
                    joints = other;
                }
            }
        }
        if error(&joints) == before {
            step /= 2.0;
        }
    }
    Found { joints, tries }
}
// ANCHOR_END: search
