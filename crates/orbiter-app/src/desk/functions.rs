//! The window with tools that not every flight needs.
//!
//! Port of: Src/Orbiter/DlgFunction.cpp

use bevy::prelude::*;
use bevy_egui::egui::Ui;
use orbiter_view::input::Tool;

use super::Window;
use crate::control::Wish;
use crate::extensions::OwnWindows;
use crate::work::Work;

// ANCHOR: functions
/// A list of tools, with a few words about each of them. C++: `DlgCustomCmd`.
#[derive(Default)]
pub(super) struct Functions;

impl Window for Functions {
    fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        let mut wish = None;
        let ours = [
            (
                Tool::Editor,
                "Makes ships, moves them and fills their tanks.",
            ),
            (Tool::Controls, "Doors, lamps and autopilots of your ship."),
            (Tool::Meter, "How long the last frames have taken, and why."),
        ];
        let plugins = world.get_resource::<OwnWindows>();
        let others = plugins.into_iter().flat_map(|windows| &windows.0);
        let others = others.map(|window| (Tool::Own(window.title), window.about));
        for (tool, about) in ours.into_iter().chain(others) {
            if ui.button(tool.to_string()).clicked() {
                wish = Some(Wish::Work(Work::Open(tool)));
            }
            ui.weak(about);
            ui.add_space(6.0);
        }
        wish
    }
}
// ANCHOR_END: functions
