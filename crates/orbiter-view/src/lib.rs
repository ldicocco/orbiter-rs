//! Draws the simulated world. It reads the world of `orbiter-sim` and never changes it.
//!
//! New: the original leaves drawing to a graphics client for Direct3D 9. That client has
//!   another license (LGPL), so nothing here is taken from it.

pub mod air;
pub mod arrows;
pub mod bases;
pub mod camera;
pub mod clouds;
pub mod displays;
pub mod fire;
pub mod frame;
pub mod globes;
pub mod hud;
pub mod input;
pub mod labels;
pub mod lamps;
pub mod landmarks;
mod letters;
pub mod lines;
pub mod models;
pub mod pad;
pub mod panels;
pub mod quality;
pub mod saving;
pub mod sound;
pub mod stars;
pub mod terrain;

use bevy::prelude::*;
use orbiter_core::glam::DVec3;
use orbiter_sim::State;
use orbiter_sim::session::FlightResources;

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
        app.init_flight_resource::<Eye>()
            .configure_sets(
                PostUpdate,
                (Look, Place).chain().before(TransformSystems::Propagate),
            )
            .add_plugins((
                air::plugin,
                clouds::plugin,
                globes::plugin,
                terrain::plugin,
                stars::plugin,
                lines::plugin,
                models::plugin,
                bases::plugin,
                fire::plugin,
                lamps::plugin,
                letters::plugin,
                quality::plugin,
            ))
            .add_systems(PostUpdate, place_bodies.in_set(Place));
    }
}

/// The systems that decide where the camera is.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Look;

/// The systems that place things in the scene. The camera has its place already.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Place;

fn place_bodies(eye: Res<Eye>, mut bodies: Query<(&State, &mut Transform)>) {
    for (state, mut transform) in &mut bodies {
        transform.translation = frame::relative(state.position, eye.0);
    }
}
// ANCHOR_END: eye
