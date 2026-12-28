//! The simulator's window. For now it shows that the parts fit together: the Earth, the
//! Moon and the Sun at their true sizes and distances, standing still.
//!
//! New: the original's `Orbiter.cpp` is a Windows application around a message loop.
//!
//! Run with: `cargo run --release`. Drag to look around, scroll to change the distance.

mod first_light;

use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::{WgpuFeatures, WgpuSettings};
use orbiter_core::constants::MJD_J2000;
use orbiter_sim::{SimulationPlugin, advance};
use orbiter_view::ViewPlugin;

fn main() -> AppExit {
    let window = Window {
        title: "orbiter-rs".to_owned(),
        ..default()
    };
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(window),
                    ..default()
                })
                .set(renderer()),
        )
        .add_plugins((SimulationPlugin { start: MJD_J2000 }, ViewPlugin))
        .add_plugins(first_light::plugin)
        .add_systems(Update, step_with_the_frame)
        .run()
}

// ANCHOR: renderer
/// Bevy's renderer without wgpu's experimental features.
///
/// By default Bevy asks for everything that the graphics driver lists. Mesa's software
/// driver, which virtual machines use, lists cooperative matrices, a feature for machine
/// learning, and then refuses to start with them (Mesa 26.2, wgpu 30).
fn renderer() -> RenderPlugin {
    RenderPlugin {
        render_creation: WgpuSettings {
            disabled_features: Some(WgpuFeatures::all_experimental_mask()),
            ..default()
        }
        .into(),
        ..default()
    }
}
// ANCHOR_END: renderer

/// One step of the simulation for every frame of the window, as in the original.
fn step_with_the_frame(world: &mut World) {
    let frame = world.resource::<Time<Real>>().delta_secs_f64();
    if frame > 0.0 {
        advance(world, frame);
    }
}
