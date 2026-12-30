//! The window that asks for the name of a saved flight.
//!
//! Port of: Src/Plugin/ScnEditor/Editor.cpp

use bevy::prelude::*;
use bevy_egui::egui::{Button, Key, TextEdit, Ui};

use super::Window;
use crate::control::Wish;
use crate::logbook::file_of;
use crate::stage::{Current, Flights};
use crate::work::Work;

// ANCHOR: save
/// Saves the flight. C++: `ScnEditor::SaveScenario`.
#[derive(Default)]
pub(super) struct Save {
    name: Option<String>,
}

impl Window for Save {
    fn size(&self) -> [f32; 2] {
        [320.0, 120.0]
    }

    fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        let current = world.get_resource::<Current>();
        let name = self.name.get_or_insert_with(|| {
            current
                .map(|current| current.name.clone())
                .unwrap_or_default()
        });
        ui.label("The flight can go on later from the Launchpad, under this name:");
        let field = ui.add(TextEdit::singleline(name).desired_width(f32::INFINITY));
        let enter =
            field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
        let name = name.trim();
        let places = world
            .get_resource::<Flights>()
            .and_then(|flights| flights.0.as_ref());
        let is_there =
            places.is_some_and(|places| file_of(places.flights(), name).exists());
        let word = if is_there {
            "Replace the old one"
        } else {
            "Save"
        };
        let mut wish = None;
        ui.horizontal(|ui| {
            let save = ui.add_enabled(!name.is_empty(), Button::new(word));
            if save.clicked() || enter && !is_there && !name.is_empty() {
                wish = Some(Wish::Work(Work::SaveAs(name.to_owned())));
            }
            if ui
                .button("Quicksave")
                .on_hover_text("With a number, under the old name")
                .clicked()
            {
                wish = Some(Wish::Save);
            }
        });
        wish
    }
}
// ANCHOR_END: save
