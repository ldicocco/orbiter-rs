//! A list of what happens in a film to no ship in particular: notes, views and the time
//! warp.
//!
//! Port of: Src/Orbiter/PlaybackEd.cpp
//! Not ported: a page of its own for every kind of event

use bevy::prelude::*;
use bevy_egui::egui::{Color32, DragValue, Grid, ScrollArea, TextEdit, Ui};
use orbiter_core::camera::Preset;
use orbiter_core::recording::{Cut, Event};
use orbiter_sim::Clock;
use orbiter_sim::playback::Film;
use orbiter_view::camera::Observer;

use crate::work::Work;

// ANCHOR: cues
/// The events while somebody changes them. C++: `DlgPlaybackEditor`.
pub(super) struct Cues {
    /// In the order of their times.
    events: Vec<(f64, Event)>,
    selected: Option<usize>,
    /// The line of the selected one, as somebody is typing it.
    line: String,
    has_changed: bool,
}

impl Cues {
    pub(super) fn new(events: Vec<(f64, Event)>) -> Self {
        Self {
            events,
            selected: None,
            line: String::new(),
            has_changed: false,
        }
    }

    /// Puts an event where it belongs, and selects it. C++: `InsertEvent`.
    fn insert(&mut self, time: f64, event: Event) {
        self.line = event.to_string();
        let place = self.events.partition_point(|(other, _)| *other <= time);
        self.events.insert(place, (time, event));
        self.selected = Some(place);
        self.has_changed = true;
    }

    /// Shows the list, and below it the line of one event.
    pub(super) fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Work> {
        let film = world.get_resource::<Film>();
        let now = film.map(|film| film.time(world.resource::<Clock>()));
        self.list(ui, now);
        self.change(ui);
        ui.horizontal(|ui| {
            ui.label("New:");
            let time = now.unwrap_or_default().max(0.0);
            for (name, event) in [
                ("Note", Some(Event::Note("A new note.".to_owned()))),
                ("End of the note", Some(Event::NoteOff)),
                ("This view", this_view(world)),
                ("Time warp", Some(Event::Warp(1.0, 0.0))),
            ] {
                if let Some(event) = event
                    && ui.button(name).clicked()
                {
                    self.insert(time, event);
                }
            }
        });
        let save = ui.add_enabled_ui(self.has_changed, |ui| ui.button("Save"));
        save.inner.clicked().then(|| {
            self.has_changed = false;
            Work::SaveCues(self.events.clone())
        })
    }
    // ANCHOR_END: cues

    fn list(&mut self, ui: &mut Ui, now: Option<f64>) {
        let area = ScrollArea::vertical().max_height(180.0).auto_shrink(false);
        area.show(ui, |ui| {
            Grid::new("cues")
                .num_columns(2)
                .striped(true)
                .show(ui, |ui| {
                    for (number, (time, event)) in self.events.iter().enumerate() {
                        let is_over = now.is_some_and(|now| *time <= now);
                        let text = event.to_string();
                        let time = format!("{time:.2}");
                        if is_over {
                            ui.weak(time);
                        } else {
                            ui.monospace(time);
                        }
                        let is_selected = self.selected == Some(number);
                        let first: String = text.chars().take(48).collect();
                        let row = ui.selectable_label(is_selected, first);
                        if row.clicked() {
                            (self.selected, self.line) = (Some(number), text);
                        }
                        ui.end_row();
                    }
                });
        });
    }

    // ANCHOR: change
    /// The selected event as a line of the file. As long as it says nothing, the old event
    /// stays. C++: `PlaybackEvent::DrawEdit`.
    fn change(&mut self, ui: &mut Ui) {
        let Some(number) = self.selected.filter(|n| *n < self.events.len()) else {
            return;
        };
        let (mut time, _) = self.events[number];
        let mut is_wanted = true;
        ui.horizontal(|ui| {
            let field = DragValue::new(&mut time).speed(0.1).suffix(" s");
            ui.add(field.range(0.0..=f64::MAX).max_decimals(2));
            is_wanted = !ui.button("Delete").clicked();
        });
        let field = TextEdit::multiline(&mut self.line).desired_rows(2);
        let is_new = ui.add(field.desired_width(f32::INFINITY)).changed();
        let event = self.line.replace('\n', " ").parse::<Event>();
        if event.is_err() {
            ui.colored_label(Color32::LIGHT_RED, "The film does not know this.");
        }
        let (old_time, old) = &self.events[number];
        if is_wanted && !is_new && *old_time == time {
            return;
        }
        let event = event.unwrap_or_else(|_| old.clone());
        self.events.remove(number);
        self.selected = None;
        self.has_changed = true;
        if is_wanted {
            let line = std::mem::take(&mut self.line);
            self.insert(time, event);
            // What somebody is typing stays as it is.
            self.line = line;
        }
    }
    // ANCHOR_END: change
}

/// The view that the camera has at the moment.
fn this_view(world: &World) -> Option<Event> {
    let names = |thing| world.get::<Name>(thing).map(ToString::to_string);
    let setting = world.get_resource::<Observer>()?.setting(names)?;
    Some(Event::Camera(Cut::Set(Box::new(Preset(setting)))))
}
