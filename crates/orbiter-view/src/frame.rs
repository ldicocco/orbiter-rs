//! The border between the simulation and the picture.
//!
//! New: the original's frames and Direct3D's are both left-handed, and it needs no such
//!   border. Bevy is right-handed.
//!
//! On one side are positions in `f64`, in the original's left-handed frame, up to billions
//! of kilometers long. On the other side are Bevy's `f32`, right-handed, with the camera at
//! the origin. Only the functions of this module cross it, and they do three things at
//! once: subtract the camera's place, round, and turn the z axis around.

use bevy::prelude::*;
use orbiter_core::glam::{DAffine3, DQuat, DVec3};

// ANCHOR: frame
/// The place of `position` as seen from `eye`.
///
/// The difference is taken in `f64`, before anything is rounded: a bolt of a ship near
/// Saturn stays where it is, because only its distance from the camera becomes `f32`.
pub fn relative(position: DVec3, eye: DVec3) -> Vec3 {
    direction(position - eye)
}

/// A direction, or a vector that is already relative to the camera.
pub fn direction(vector: DVec3) -> Vec3 {
    (vector * DVec3::new(1.0, 1.0, -1.0)).as_vec3()
}

/// The same rotation, seen in the mirror: `R' = M R M` with `M = diag(1, 1, -1)`.
///
/// The axis of a rotation is not an ordinary vector. The mirror keeps its part along z
/// and reverses the others.
pub fn rotation(rotation: DQuat) -> Quat {
    let DQuat { x, y, z, w } = rotation;
    DQuat::from_xyzw(-x, -y, z, w).as_quat()
}
// ANCHOR_END: frame

/// A direction in the scene, such as that in which the camera looks, back in the frame
/// of the simulation.
pub(crate) fn from_scene(direction: Vec3) -> DVec3 {
    direction.as_dvec3() * DVec3::new(1.0, 1.0, -1.0)
}

// ANCHOR: transform
/// Where a part of a ship is, against the axes of the ship. A part that grows does so along
/// these axes.
pub fn transform(change: DAffine3) -> Transform {
    let (scale, turn, shift) = change.to_scale_rotation_translation();
    Transform {
        translation: direction(shift),
        rotation: rotation(turn),
        scale: scale.as_vec3(),
    }
}
// ANCHOR_END: transform

#[cfg(test)]
mod tests {
    use super::*;

    // ANCHOR: test_saturn
    #[test]
    fn a_meter_near_saturn_is_still_a_meter() {
        let ship = DVec3::new(1.43e12, 3.0e10, -2.0e11);
        let bolt = ship + DVec3::new(0.0, 0.0, 1.0);
        let seen = relative(bolt, ship);
        assert!((seen - Vec3::NEG_Z).length() < 1e-3);
        // Rounded first, the two are the same point, or many kilometers apart.
        assert_ne!((bolt.as_vec3() - ship.as_vec3()).length(), 1.0);
    }
    // ANCHOR_END: test_saturn

    #[test]
    fn turning_and_mirroring_can_be_exchanged() {
        let turn = DQuat::from_scaled_axis(DVec3::new(0.4, -1.1, 0.7));
        for vector in [DVec3::X, DVec3::Y, DVec3::Z, DVec3::new(1.0, 2.0, 3.0)] {
            let turned_first = direction(turn * vector);
            let mirrored_first = rotation(turn) * direction(vector);
            assert!((turned_first - mirrored_first).length() < 1e-6);
        }
    }

    #[test]
    fn the_way_back_ends_at_the_beginning() {
        let way = DVec3::new(1.0, 2.0, 3.0);
        assert_eq!(from_scene(direction(way)), way);
    }

    #[test]
    fn the_mirror_changes_the_hand() {
        let [x, y, z] = [DVec3::X, DVec3::Y, DVec3::Z].map(direction);
        assert_eq!(x.cross(y), -z);
    }
}
