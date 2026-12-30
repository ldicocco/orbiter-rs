//! The window that saves pictures of the scene.
//!
//! Port of: Src/Orbiter/DlgCapture.cpp

use bevy::prelude::*;
use bevy_egui::egui::{DragValue, Ui};

use super::Window;
use crate::control::Wish;
use crate::pictures::{Shoot, Wanted, folder};
use crate::work::Work;

// ANCHOR: pictures
/// One picture, or many of them for a video. C++: `DlgCapture`.
pub(super) struct Pictures {
    hides: bool,
    rate: f64,
}

impl Default for Pictures {
    fn default() -> Self {
        Self {
            hides: true,
            rate: 25.0,
        }
    }
}

impl Window for Pictures {
    fn size(&self) -> [f32; 2] {
        [340.0, 220.0]
    }

    fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        let Self { hides, rate } = self;
        let mut work = None;
        if let Some(folder) = folder(world) {
            ui.label("Pictures go into this folder:");
            ui.weak(folder.display().to_string());
        }
        ui.checkbox(hides, "Without boxes, buttons and windows");
        let wanted = |rate| {
            Work::Picture(Wanted {
                hides: *hides,
                rate,
            })
        };
        let count = world.get_resource::<Shoot>().and_then(Shoot::count);
        ui.add_enabled_ui(count.is_none(), |ui| {
            if ui.button("Take one picture").clicked() {
                work = Some(wanted(None));
            }
        });
        ui.separator();
        ui.label("Many pictures for a video. The keys Esc and Pause work.");
        ui.horizontal(|ui| {
            let number = DragValue::new(rate).range(1.0..=120.0).fixed_decimals(0);
            ui.add_enabled(count.is_none(), number);
            ui.label("pictures per second");
            if let Some(count) = count {
                if ui.button("Stop").clicked() {
                    work = Some(Work::NoPictures);
                }
                ui.label(format!("{count} so far"));
            } else if ui.button("Begin").clicked() {
                work = Some(wanted(Some(*rate)));
            }
        });
        work.map(Wish::Work)
    }
}
// ANCHOR_END: pictures
