//! Places where a ship holds another one: how the load sits there, and how it moves with a
//! robot arm.
//!
//! Port of: Src/Orbiter/Vessel.cpp

use glam::{DAffine3, DQuat};

use crate::docking::mated;
use crate::frames::Frame;
use crate::vessel::{Attachment, Port};

// ANCHOR: grip
/// An attachment point has the three vectors of a docking port.
impl From<&Attachment> for Port {
    fn from(point: &Attachment) -> Self {
        Self {
            place: point.place,
            direction: point.direction,
            up: point.up,
            channel: None,
        }
    }
}

impl Attachment {
    /// The axes of this point in those of its ship.
    pub fn frame(&self) -> Frame {
        Port::from(self).frame()
    }

    /// How a load sits here that hangs with its `hook` on this point: its axes in those
    /// of the point. A loose point lets it keep its `attitude` in the axes of the ship.
    /// C++: `Vessel::InitAttachmentToParent`.
    pub fn grip(&self, hook: &Attachment, attitude: Option<DQuat>) -> Frame {
        let load = match attitude.filter(|_| self.is_loose) {
            Some(rotation) => Frame {
                origin: self.place - rotation * hook.place,
                rotation,
            },
            None => mated(&self.into(), &hook.into()),
        };
        self.frame().inverse() * load
    }
}
// ANCHOR_END: grip

// ANCHOR: arm
impl Attachment {
    /// This point where the animations have carried it. `changes` are those of
    /// [`Animations::changes`](crate::animation::Animations::changes).
    /// C++: `Vessel::SetAttachmentParams`.
    pub fn moved(&self, changes: &[DAffine3]) -> Self {
        let Some(change) = self.part.and_then(|part| changes.get(part)) else {
            return self.clone();
        };
        let turned = |direction| change.transform_vector3(direction).normalize();
        Self {
            place: change.transform_point3(self.place),
            direction: turned(self.direction),
            up: turned(self.up),
            ..self.clone()
        }
    }

    /// Whether a hook has the mark for which this point looks: a point `X` takes `XS`.
    pub fn fits(&self, hook: &Attachment) -> bool {
        !self.to_parent && hook.to_parent && hook.name.starts_with(&self.name)
    }
}
// ANCHOR_END: arm

#[cfg(test)]
mod tests {
    use std::f64::consts::FRAC_PI_2;

    use glam::{DMat3, DVec3};
    use orbiter_golden::{Value, assert_near, cases, number, numbers, section};

    use super::*;
    use crate::animation::{Animation, Animations, Motion, MovingPart};
    use crate::composite::carried;
    use crate::gravity::StateVector;
    use crate::rigid::Turning;

    fn vector(value: &Value) -> DVec3 {
        numbers(value).into()
    }

    fn point(value: &Value, is_loose: bool) -> Attachment {
        Attachment {
            to_parent: false,
            place: vector(&value["place"]),
            direction: vector(&value["direction"]),
            up: vector(&value["up"]),
            name: String::new(),
            is_loose,
            part: None,
        }
    }

    fn axes(value: &Value) -> DQuat {
        let axis = |name: &str| vector(&value[name]);
        DQuat::from_mat3(&DMat3::from_cols(axis("x"), axis("y"), axis("z")))
    }

    fn assert_axes(rotation: DQuat, value: &Value) {
        for (axis, name) in [(DVec3::X, "x"), (DVec3::Y, "y"), (DVec3::Z, "z")] {
            assert_near(rotation * axis, numbers(&value[name]), 1e-13);
        }
    }

    // ANCHOR: test_golden
    /// A ship is caught, carried to another place by an arm, and let go.
    #[test]
    fn a_load_goes_where_the_original_carries_it() {
        for case in cases(&section("docking", "attached")) {
            let is_loose = case["loose"] == true;
            let hook = point(&case["hook"], false);
            let hold = point(&case["hold"], is_loose);
            let moved = point(&case["moved_hold"], is_loose);
            let parent = Turning {
                attitude: axes(&case["parent"]),
                spin: vector(&case["spin"]),
            };
            let attitude = parent.attitude.inverse() * axes(&case["child"]);
            let grip = hold.grip(&hook, Some(attitude));
            for (hold, name) in [(&hold, "caught"), (&moved, "moved")] {
                let load = hold.frame() * grip;
                assert_near(load.origin, numbers(&case[name]["place"]), 1e-12);
                assert_axes(load.rotation, &case[name]);
            }

            let state = StateVector {
                position: vector(&case["position"]),
                velocity: vector(&case["velocity"]),
            };
            let (state, turning) = carried((state, parent), &(moved.frame() * grip));
            let push = number(&case["push"]) * (parent.attitude * moved.direction);
            let after = &case["released"];
            assert_near(state.position, numbers(&after["position"]), 1e-12);
            assert_near(state.velocity + push, numbers(&after["velocity"]), 1e-12);
            assert_near(turning.spin, numbers(&after["spin"]), 1e-14);
            assert_axes(turning.attitude, after);
        }
    }
    // ANCHOR_END: test_golden

    // ANCHOR: test_arm
    /// An arm of two meters that turns up about its shoulder, with a hand at its end.
    #[test]
    fn a_hand_moves_with_its_arm() {
        let arm = Animations {
            list: vec![Animation {
                drawn: 0.0,
                start: 0.0,
                word: None,
            }],
            parts: vec![MovingPart {
                animation: 0,
                during: [0.0, 1.0],
                mesh: 0,
                groups: Vec::new(),
                motion: Motion::Turn {
                    hinge: DVec3::Y,
                    axis: DVec3::NEG_X,
                    angle: FRAC_PI_2,
                },
                parent: None,
            }],
        };
        let hand = Attachment {
            to_parent: false,
            place: DVec3::new(0.0, 1.0, 2.0),
            direction: DVec3::Z,
            up: DVec3::Y,
            name: "G".to_owned(),
            is_loose: true,
            part: Some(0),
        };
        let raised = hand.moved(&arm.changes(&[1.0]));
        assert!(raised.place.distance(DVec3::Y * 3.0) < 1e-15);
        assert!(raised.direction.distance(DVec3::Y) < 1e-15);
        assert!(raised.up.distance(DVec3::NEG_Z) < 1e-15);
        let resting = hand.moved(&arm.changes(&[0.0]));
        assert_eq!(resting, hand);

        let hook = |name: &str| Attachment {
            to_parent: true,
            name: name.to_owned(),
            ..hand.clone()
        };
        assert!(hand.fits(&hook("GS")) && !hand.fits(&hook("XS")));
        assert!(!hand.fits(&hand));
    }
    // ANCHOR_END: test_arm
}
