//! The window of the time: how fast it goes, and which date it is.
//!
//! Port of: Src/Orbiter/DlgTacc.cpp, Src/Plugin/ScnEditor/Editor.cpp
//!
//! In the original the date is a page of the scenario editor.

use bevy::prelude::*;
use bevy_egui::egui::{ComboBox, Grid, Slider, TextEdit, Ui};
use orbiter_core::dates::{Date, julian_centuries, tt_to_utc, utc_to_tt};
use orbiter_core::time::SimClock;
use orbiter_sim::Clock;
use orbiter_sim::jump::{Moves, Way};

use super::Window;
use crate::control::{Paused, Wish};
use crate::work::Work;

// ANCHOR: time
/// The clock of the simulation. C++: `DlgTacc`, `EditorTab_Date`.
#[derive(Default)]
pub(super) struct Time {
    /// The date that somebody is typing.
    date: String,
    moves: Moves,
}

impl Window for Time {
    fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        let speed = speed(ui, world);
        ui.separator();
        speed.or(self.date(ui, world))
    }
}

/// How fast the time goes.
fn speed(ui: &mut Ui, world: &World) -> Option<Wish> {
    let mut wish = None;
    let clock = world.resource::<Clock>();
    let paused = world.resource::<Paused>().0;
    let warp = clock.warp();
    ui.horizontal(|ui| {
        if ui.selectable_label(paused, "Pause").clicked() {
            wish = Some(Wish::Pause);
        }
        // As in the original, the speed cannot be changed while the time stands still.
        ui.add_enabled_ui(!paused, |ui| {
            for (speed, name) in [
                (0.1, "0.1x"),
                (1.0, "1x"),
                (10.0, "10x"),
                (100.0, "100x"),
                (1e3, "1000x"),
                (1e4, "10000x"),
            ] {
                if ui.selectable_label(warp == speed, name).clicked() {
                    wish = Some(Wish::Work(Work::Speed(speed)));
                }
            }
        });
    });
    ui.add_enabled_ui(!paused, |ui| {
        let [slowest, fastest] = SimClock::WARP_LIMITS;
        let mut speed = warp;
        let slider = Slider::new(&mut speed, slowest..=fastest).logarithmic(true);
        if ui.add(slider.suffix("x")).changed() {
            wish = Some(Wish::Work(Work::Speed(speed)));
        }
    });
    wish
}
// ANCHOR_END: time

impl Time {
    // ANCHOR: date
    /// The date in several calendars, and the way to another one.
    fn date(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        let mut wish = None;
        let date = world.resource::<Clock>().date();
        let utc = tt_to_utc(date);
        Grid::new("dates").num_columns(2).show(ui, |ui| {
            for (name, value) in [
                ("Universal time", Date::from_mjd(utc).to_string()),
                ("Modified Julian date, UTC", format!("{utc:.6}")),
                ("Modified Julian date, TT", format!("{date:.6}")),
                ("Julian date, TT", format!("{:.6}", date + 2_400_000.5)),
                (
                    "Centuries since 2000",
                    format!("{:.8}", julian_centuries(date)),
                ),
            ] {
                ui.weak(name);
                ui.monospace(value);
                ui.end_row();
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            let hint = "2026-12-31 18:00, or 61405.75";
            let field = TextEdit::singleline(&mut self.date).hint_text(hint);
            ui.add(field.desired_width(210.0));
            let wanted = read_date(&self.date);
            let go = ui.add_enabled(
                wanted.is_some(),
                bevy_egui::egui::Button::new("Go there"),
            );
            if let Some(date) = wanted.filter(|_| go.clicked()) {
                wish = Some(Wish::Work(Work::Jump(date, self.moves)));
            }
            if ui.button("Now").clicked() {
                wish = Some(Wish::Now);
            }
        });
        let Moves { orbiting, falling } = &mut self.moves;
        for (name, way) in [
            ("Ships in orbit", orbiting),
            ("Ships that would hit the ground", falling),
        ] {
            ui.horizontal(|ui| {
                ui.label(name);
                let ways = ComboBox::from_id_salt(name).selected_text(describe(*way));
                ways.show_ui(ui, |ui| {
                    for other in [Way::Orbit, Way::Space, Way::Ground, Way::Vanish] {
                        ui.selectable_value(way, other, describe(other));
                    }
                });
            });
        }
        wish
    }
    // ANCHOR_END: date
}

fn describe(way: Way) -> &'static str {
    match way {
        Way::Orbit => "move along their orbit",
        Way::Space => "stay beside their planet",
        Way::Ground => "turn with the ground",
        Way::Vanish => "disappear",
    }
}

// ANCHOR: read_date
/// A date in terrestrial time from what somebody has typed: a calendar date or a modified
/// Julian date, both in UTC.
fn read_date(text: &str) -> Option<f64> {
    let text = text.trim();
    let number = text.parse::<f64>().ok().filter(|date| date.is_finite());
    let utc = number.or_else(|| Some(text.parse::<Date>().ok()?.mjd()))?;
    // The theories of the planets hold for some thousand years.
    let is_known = (-1.0e6..1.0e6).contains(&utc);
    is_known.then(|| utc_to_tt(utc))
}
// ANCHOR_END: read_date

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_has_two_forms() {
        let expected = Some(utc_to_tt(Date::new(2026, 12, 31).at(18, 0, 0).mjd()));
        for text in ["2026-12-31 18:00", " 2026-12-31T18:00:00 ", "61405.75"] {
            assert_eq!(read_date(text), expected, "{text}");
        }
        for text in ["", "tomorrow", "2026-13-01", "inf", "NaN", "1e9"] {
            assert_eq!(read_date(text), None, "{text}");
        }
    }
}
