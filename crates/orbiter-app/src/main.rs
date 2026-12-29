//! The simulator's window: an orrery with the original's planets, moons and ships.
//!
//! New: the original's `Orbiter.cpp` is a Windows application around a message loop.
//!
//! Run with: `cargo run --release`, and with `-- --help` for the options. Without the
//! original's files it shows only the Earth and the Moon ([`first_light`]).

mod control;
mod first_light;
#[cfg(feature = "screenshots")]
mod offscreen;
mod options;
mod orrery;
mod panel;

use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::{WgpuFeatures, WgpuSettings};
use orbiter_core::constants::MJD_J2000;
use orbiter_core::files::Installation;
use orbiter_sim::SimulationPlugin;
use orbiter_view::globes::Pictures;
use orbiter_view::input::Keymap;
use orbiter_view::{ViewPlugin, camera};

use crate::options::{HELP, Options};

// ANCHOR: main
fn main() -> AppExit {
    let options = match Options::parse(std::env::args_os().skip(1)) {
        Ok(Some(options)) => options,
        Ok(None) => {
            print!("{HELP}");
            return AppExit::Success;
        }
        Err(mistake) => {
            eprintln!("{mistake}\n\n{HELP}");
            return AppExit::error();
        }
    };
    let folder = options.data.clone().unwrap_or_else(|| "data".into());
    let orbiter = Installation::new(&folder);
    let keymap = keymap(&orbiter);
    if options.keys {
        print!("{keymap}");
        return AppExit::Success;
    }
    let mut app = App::new();
    app.add_plugins(window())
        .add_plugins(SimulationPlugin { start: MJD_J2000 })
        .add_plugins(control::plugin);

    #[cfg(feature = "screenshots")]
    if std::env::var_os("ORBITER_OFFSCREEN").is_some() {
        app.add_plugins(offscreen::plugin);
    }

    if options.data.is_none() && orbiter.find("Config/Sol.cfg").is_err() {
        // DIVERGES: the original does not start without its files.
        app.add_plugins((ViewPlugin, first_light::plugin));
        return app.run();
    }
    match orrery::load(&orbiter, &options) {
        Ok(loaded) => {
            app.insert_resource(keymap);
            app.insert_resource(Pictures(orbiter))
                .add_plugins((ViewPlugin, camera::plugin));
            if !options.bare {
                app.add_plugins(panel::plugin);
            }
            orrery::open(app.world_mut(), loaded, &options);
            app.run()
        }
        Err(error) => {
            eprintln!("{error}");
            AppExit::error()
        }
    }
}
// ANCHOR_END: main

/// The keys of the original, changed by the pilot's file `keymap.cfg`, if there is one.
fn keymap(orbiter: &Installation) -> Keymap {
    let mut keymap = Keymap::default();
    if let Ok(file) = orbiter.read("keymap.cfg") {
        keymap.read(&file.text);
    }
    keymap
}

/// Bevy with a window of ours.
fn window() -> impl PluginGroup {
    let window = Window {
        title: "orbiter-rs".to_owned(),
        ..default()
    };
    DefaultPlugins
        .set(WindowPlugin {
            primary_window: Some(window),
            ..default()
        })
        .set(renderer())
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
