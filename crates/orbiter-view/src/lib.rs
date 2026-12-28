//! Draws the simulated world. It reads the world of `orbiter-sim` and never changes it.
//!
//! New: the original leaves drawing to a graphics client for Direct3D 9. That client has
//!   another license (LGPL), so nothing here is taken from it.

pub mod frame;

use bevy::prelude::*;
use orbiter_core::glam::DVec3;
use orbiter_sim::State;

// ANCHOR: eye
/// Where the camera is in the simulated world.
///
/// Bevy's camera itself stays at the origin of the scene, and the world moves around it.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Eye(pub DVec3);

/// Keeps the scene around the [`Eye`]: every body with a [`State`] and a [`Transform`] is
/// placed relative to it.
pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Eye>()
            .add_systems(PostUpdate, place_bodies.before(TransformSystems::Propagate));
    }
}

fn place_bodies(eye: Res<Eye>, mut bodies: Query<(&State, &mut Transform)>) {
    for (state, mut transform) in &mut bodies {
        transform.translation = frame::relative(state.position, eye.0);
    }
}
// ANCHOR_END: eye
