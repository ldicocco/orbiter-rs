//! Parts of a ship that move: flaps, doors, landing gears, robot arms.
//!
//! Port of: Src/Orbiter/Vessel.cpp
//!
//! In the original a part can also be a list of points without a mesh, such as the hand
//! of a robot arm. Here the point says on which part it sits: see `vessel::Attachment`.
//!
//! The original moves the corners of a mesh step by step, from where the last step left
//! them. Here the place of a part is computed from the state alone, every time.

use std::borrow::Cow;

use glam::{DAffine3, DQuat, DVec3};

// ANCHOR: animation
/// Everything on a ship that can move.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Animations {
    /// The animations.
    pub list: Vec<Animation>,
    /// The parts that they move. A part that hangs on another one comes after it.
    pub parts: Vec<MovingPart>,
}

/// Something with a state between 0 and 1, such as a landing gear. C++: `ANIMATION`.
#[derive(Clone, Debug, PartialEq)]
pub struct Animation {
    /// The state in which the ship is drawn in its mesh file. C++: `defstate`.
    pub drawn: f64,
    /// The state in which the ship begins.
    pub start: f64,
    /// How a scenario writes its state.
    pub word: Option<Word>,
}

/// One movement of some groups of a mesh. C++: `ANIMATIONCOMP`, `MGROUP_TRANSFORM`.
#[derive(Clone, Debug, PartialEq)]
pub struct MovingPart {
    /// The animation, as an index.
    pub animation: usize,
    /// The states at which the movement begins and ends.
    pub during: [f64; 2],
    /// The mesh, as an index.
    pub mesh: usize,
    /// The groups of the mesh, as indices.
    pub groups: Vec<usize>,
    /// What happens to them from the beginning to the end.
    pub motion: Motion,
    /// The part on which this one hangs, as a hand on an arm.
    pub parent: Option<usize>,
}

/// How a part moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// It turns around an axis through a hinge. C++: `MGROUP_ROTATE`.
    Turn {
        /// A place on the axis.
        hinge: DVec3,
        /// The direction of the axis, with the length 1.
        axis: DVec3,
        /// The whole angle, in radians.
        angle: f64,
    },
    /// It moves along a line, by this vector. C++: `MGROUP_TRANSLATE`.
    Shift(DVec3),
    /// It grows by these factors, away from a center. C++: `MGROUP_SCALE`.
    Grow {
        /// The place that stays where it is.
        center: DVec3,
        /// The factors along the three axes.
        factors: DVec3,
    },
}
// ANCHOR_END: animation

// ANCHOR: word
/// How a scenario writes the state of an animation. The ships of the original have learned
/// this at different times.
#[derive(Clone, Debug, PartialEq)]
pub enum Word {
    /// `GEAR 1 0`: the state, and how much it changes in a second. C++: `AnimState2`.
    Speed(Cow<'static, str>),
    /// `GEAR 3 0.5`: 0 for closed, 1 for open, 2 for closing and 3 for opening, and
    /// then the state. C++: `AnimState`, `ShuttleA::DoorStatus`.
    Door {
        /// The word.
        word: Cow<'static, str>,
        /// How much the state changes in a second while it does.
        speed: f64,
        /// Whether what the file calls closed is the state 1 here.
        is_reversed: bool,
    },
    /// `PODANGLE 1.5708 1.5708`: angles in radians, one for each of several animations.
    Angle {
        /// The word.
        word: Cow<'static, str>,
        /// The place of this one in the line.
        place: usize,
        /// The angle at the state 1.
        whole: f64,
    },
}
// ANCHOR_END: word

// ANCHOR: meaning
impl Word {
    /// The word itself.
    pub fn key(&self) -> &str {
        match self {
            Self::Speed(word) | Self::Door { word, .. } | Self::Angle { word, .. } => {
                word
            }
        }
    }

    /// The state for the numbers behind the word, and how much it changes in a second.
    /// C++: `AnimState::State`.
    pub fn meaning(&self, numbers: &[f64]) -> Option<(f64, f64)> {
        match *self {
            Self::Speed(_) => {
                let speed = numbers.get(1).copied().unwrap_or(0.0);
                Some((*numbers.first()?, speed))
            }
            Self::Door {
                speed, is_reversed, ..
            } => {
                let &[status, state, ..] = numbers else {
                    return None;
                };
                let speed = match status {
                    2.0 => -speed,
                    3.0 => speed,
                    _ => 0.0,
                };
                Some(if is_reversed {
                    (1.0 - state, -speed)
                } else {
                    (state, speed)
                })
            }
            Self::Angle { place, whole, .. } => {
                Some((numbers.get(place)? / whole, 0.0))
            }
        }
    }
}
// ANCHOR_END: meaning

// ANCHOR: motion
impl Motion {
    /// The movement from one part of the way to another one.
    fn between(self, from: f64, to: f64) -> DAffine3 {
        /// The same movement, but around another place than the origin.
        fn around(place: DVec3, inner: DAffine3) -> DAffine3 {
            DAffine3::from_translation(place)
                * inner
                * DAffine3::from_translation(-place)
        }
        match self {
            Self::Turn { hinge, axis, angle } => {
                let turn = DQuat::from_axis_angle(axis, (to - from) * angle);
                around(hinge, DAffine3::from_quat(turn))
            }
            Self::Shift(shift) => DAffine3::from_translation((to - from) * shift),
            Self::Grow { center, factors } => {
                let size = |part: f64| DVec3::ONE + part * (factors - DVec3::ONE);
                around(center, DAffine3::from_scale(size(to) / size(from)))
            }
        }
    }
}

impl Animations {
    /// Where all parts are in these states of the animations: for every part the change
    /// against the mesh file. C++: `Vessel::ApplyAnimationToHullCache`.
    pub fn changes(&self, states: &[f64]) -> Vec<DAffine3> {
        let mut changes: Vec<DAffine3> = Vec::with_capacity(self.parts.len());
        for part in &self.parts {
            let animation = self.list.get(part.animation);
            let drawn = animation.map_or(0.0, |animation| animation.drawn);
            let state = states.get(part.animation).copied().unwrap_or(drawn);
            let [begin, end] = part.during;
            let done = |state: f64| ((state - begin) / (end - begin)).clamp(0.0, 1.0);
            let own = part.motion.between(done(drawn), done(state));
            let parent = part.parent.and_then(|parent| changes.get(parent));
            changes.push(parent.map_or(own, |parent| *parent * own));
        }
        changes
    }

    /// The groups that ever move, each with its mesh.
    pub fn groups(&self) -> impl Iterator<Item = [usize; 2]> {
        self.parts
            .iter()
            .flat_map(|part| part.groups.iter().map(|&group| [part.mesh, group]))
    }

    /// The change of one group. If several parts move it, they do so in their order.
    pub fn of_group(&self, changes: &[DAffine3], group: [usize; 2]) -> DAffine3 {
        self.parts
            .iter()
            .zip(changes)
            .filter(|(part, _)| {
                part.mesh == group[0] && part.groups.contains(&group[1])
            })
            .fold(DAffine3::IDENTITY, |before, (_, change)| *change * before)
    }
}
// ANCHOR_END: motion

#[cfg(test)]
mod tests {
    use std::f64::consts::FRAC_PI_2;

    use super::*;
    use crate::ships::shuttle_pb;

    // ANCHOR: test_arm
    /// An arm of one meter along x that turns up, and a hand of one meter at its end that
    /// turns when the arm has arrived.
    #[test]
    fn a_hand_hangs_on_an_arm() {
        let part = |during, group, hinge, parent| MovingPart {
            animation: 0,
            during,
            mesh: 0,
            groups: vec![group],
            motion: Motion::Turn {
                hinge,
                axis: DVec3::Z,
                angle: FRAC_PI_2,
            },
            parent,
        };
        let arm = Animations {
            list: vec![Animation {
                drawn: 0.0,
                start: 0.0,
                word: None,
            }],
            parts: vec![
                part([0.0, 0.5], 0, DVec3::ZERO, None),
                part([0.5, 1.0], 1, DVec3::X, Some(0)),
            ],
        };
        let fingers = |state| {
            let changes = arm.changes(&[state]);
            arm.of_group(&changes, [0, 1])
                .transform_point3(2.0 * DVec3::X)
        };
        assert!(fingers(0.0).distance(2.0 * DVec3::X) < 1e-15);
        assert!(fingers(0.5).distance(2.0 * DVec3::Y) < 1e-15);
        assert!(fingers(1.0).distance(DVec3::Y - DVec3::X) < 1e-15);
    }
    // ANCHOR_END: test_arm

    // ANCHOR: test_flaps
    /// With the elevator at 1 the nose shall go up, so the ends of the flaps go up,
    /// into the air that comes from the front.
    #[test]
    fn the_flaps_of_the_shuttle_pb() {
        let animations = shuttle_pb().animations;
        let end = DVec3::new(-2.0, -0.7, -2.5);
        let height = |states: [f64; 3]| {
            let changes = animations.changes(&states);
            let flap = animations.of_group(&changes, [0, 2]);
            flap.transform_point3(end).y - end.y
        };
        assert!(height([0.5; 3]).abs() < 1e-15);
        assert!(height([0.5, 0.5, 1.0]) > 0.2);
        assert!(height([0.5, 0.5, 0.0]) < -0.2);
        // The aileron turns the same flap, around the same axis.
        assert!(height([1.0, 0.5, 0.5]) < -0.1);
    }
    // ANCHOR_END: test_flaps

    #[test]
    fn growing_starts_from_the_state_of_the_file() {
        let sail = Motion::Grow {
            center: DVec3::X,
            factors: DVec3::new(1.0, 3.0, 1.0),
        };
        // Half unfolded in the file, a point is at 2 · y, and at 3 · y at the end.
        let point = DVec3::new(1.0, 2.0, 0.0);
        let end = sail.between(0.5, 1.0).transform_point3(point);
        assert!(end.distance(DVec3::new(1.0, 3.0, 0.0)) < 1e-15);
    }
}
