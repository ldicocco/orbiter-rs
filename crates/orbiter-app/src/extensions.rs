//! What other people add to the program: ships and systems in plugins, windows, and folders
//! with files.
//!
//! Port of: Src/Orbiter/Orbiter.cpp, Src/Orbiter/OrbiterAPI.cpp, Src/Orbiter/DlgFunction.cpp
//! Not ported: libraries that are loaded while the program runs. A plugin is a part of the
//!   program

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use bevy_egui::egui::{self, Context, Ui};
use orbiter_core::files::{Installation, shelf};
use orbiter_sim::modules::Programs;

use crate::choices::Choices;
use crate::stage::Flights;

// ANCHOR: folders
/// Folders of add-ons that the program itself or its command line names.
#[derive(Resource, Clone, Debug, Default)]
pub(crate) struct OwnFolders(pub(crate) Vec<PathBuf>);

/// The files of the original together with everything that people have added: folders
/// of the program, then those on the shelf, and the ships of all plugins.
pub(crate) fn installation(world: &World, original: &Path) -> Installation {
    let own = world.get_resource::<OwnFolders>().cloned();
    let add_ons = on_shelf(world).into_iter().filter(|(_, is_used)| *is_used);
    let add_ons = add_ons.map(|(folder, _)| folder);
    let folders = own.unwrap_or_default().0.into_iter().chain(add_ons);
    let orbiter = Installation::new(original).with_add_ons(folders);
    match world.get_resource::<Programs>() {
        Some(programs) => programs.install(orbiter),
        None => orbiter,
    }
}

/// All add-ons on the shelf of the pilot, each with whether the settings want it.
pub(crate) fn on_shelf(world: &World) -> Vec<(PathBuf, bool)> {
    let flights = world.get_resource::<Flights>();
    let Some(places) = flights.and_then(|Flights(places)| places.as_ref()) else {
        return Vec::new();
    };
    let choices = world.get_resource::<Choices>();
    let without = choices.map_or(&[][..], |choices| &choices.now.folders.without);
    let is_used = |folder: &Path| without.iter().all(|name| !folder.ends_with(name));
    let folders = shelf(&places.add_ons()).into_iter();
    let folders = folders.map(|folder| (folder.clone(), is_used(&folder)));
    folders.collect()
}
// ANCHOR_END: folders

// ANCHOR: windows
/// What is in the window of a plugin. A button can change the world at once.
type Content = Box<dyn FnMut(&mut Ui, &mut World) + Send + Sync>;

/// A window that a plugin has brought.
pub(crate) struct OwnWindow {
    pub(crate) title: &'static str,
    /// A few words for the window *Functions*.
    pub(crate) about: &'static str,
    content: Content,
}

/// All these windows.
#[derive(Resource, Default)]
pub(crate) struct OwnWindows(pub(crate) Vec<OwnWindow>);

/// What a plugin needs for windows of its own.
pub trait AddWindow {
    /// Adds a window. It is on the list of the window *Functions*, with a few words about
    /// it. C++: `oapiRegisterCustomCmd`, `oapiOpenDialog`.
    fn add_window(
        &mut self,
        title: &'static str,
        about: &'static str,
        content: impl FnMut(&mut Ui, &mut World) + Send + Sync + 'static,
    ) -> &mut Self;
}

impl AddWindow for App {
    fn add_window(
        &mut self,
        title: &'static str,
        about: &'static str,
        content: impl FnMut(&mut Ui, &mut World) + Send + Sync + 'static,
    ) -> &mut Self {
        let mut windows = self.world_mut().get_resource_or_init::<OwnWindows>();
        windows.0.push(OwnWindow {
            title,
            about,
            content: Box::new(content),
        });
        self
    }
}

impl OwnWindow {
    /// Shows it. The answer is whether it stays open.
    pub(crate) fn show(&mut self, ctx: &Context, world: &mut World) -> bool {
        let mut stays = true;
        egui::Window::new(self.title)
            .open(&mut stays)
            .show(ctx, |ui| (self.content)(ui, world));
        stays
    }
}
// ANCHOR_END: windows
