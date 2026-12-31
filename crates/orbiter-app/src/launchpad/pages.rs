//! The pages of the Launchpad. They show what the program knows, and say what somebody
//! wants.
//!
//! Port of: Src/Orbiter/Launchpad.cpp, Src/Orbiter/TabScenario.cpp,
//!   Src/Orbiter/OptionsPages.cpp
//! Not ported: the pages for modules and for the display; the pictures in the descriptions
//!
//! Only the contents come from the original. Its Launchpad is a set of Windows dialogs.

use std::collections::BTreeSet;
use std::path::PathBuf;

use bevy_egui::egui;
use egui::text::{LayoutJob, TextFormat};
use egui::{Button, CollapsingHeader, Grid, RichText, ScrollArea, TextStyle, Ui};
use orbiter_core::catalog::{Folder, Preview};
use orbiter_core::dates::{Date, tt_to_utc};
use orbiter_core::description::Paragraph;
use orbiter_core::encke::LongSteps;
use orbiter_core::settings::{Controller, Settings, Sound};
use orbiter_core::sound::Fading;
use orbiter_core::stick::Role;
use orbiter_core::vessel::{FlightModel, Support};

use crate::joystick::Device;
use crate::logbook::{Choice, LAST, QUICKSAVES};

// ANCHOR: model
/// A page of the Launchpad.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Page {
    #[default]
    Flights,
    Settings,
    Files,
}

/// What the widgets change by themselves.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Form {
    /// The open page.
    pub(crate) page: Page,
    /// The words for which somebody searches.
    pub(crate) search: String,
    /// The folder that somebody is typing.
    pub(crate) folder: String,
    /// The name under which somebody wants to keep a flight.
    pub(crate) name: String,
    /// Whether somebody was asked if the saved flights shall really go.
    pub(crate) is_sure: bool,
}

/// What the program knows, for the pages to show.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Shelf {
    /// The scenarios of the original.
    pub(crate) original: Folder,
    /// The saved flights.
    pub(crate) saved: Folder,
    /// The scenarios with ships that cannot do everything here.
    pub(crate) doubtful: BTreeSet<String>,
    /// The flight that somebody has chosen.
    pub(crate) selected: Option<Choice>,
    /// What its file says, or why it cannot be read.
    pub(crate) preview: Option<Result<Preview, String>>,
    /// The folder at which somebody looks, and what it is about.
    pub(crate) folder: Option<(String, Vec<Paragraph>)>,
    /// The folder with the original's files, if there is one.
    pub(crate) data: Option<PathBuf>,
    /// Where the program has looked for it.
    pub(crate) searched: Vec<PathBuf>,
    /// Where the program writes: settings and saved flights.
    pub(crate) own: Vec<PathBuf>,
    /// The add-ons of the pilot, and the folder in which they are.
    pub(crate) add_ons: Vec<String>,
    pub(crate) add_on_folder: Option<PathBuf>,
    /// Whether there is a file with the settings of the original.
    pub(crate) has_old_settings: bool,
    /// The joysticks that are connected.
    pub(crate) devices: Vec<Device>,
    /// Why something has not worked.
    pub(crate) trouble: Option<String>,
    /// The name of the flight whose files are being read.
    pub(crate) loading: Option<String>,
}

impl Shelf {
    /// Whether the chosen flight can begin.
    fn is_ready(&self) -> bool {
        let has_flight = matches!(&self.preview, Some(Ok(_)))
            || self.selected == Some(Choice::OnlyPlanets);
        has_flight && self.loading.is_none()
    }
}

// ANCHOR: request
/// What somebody wants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Request {
    /// To know more about a flight.
    Select(Choice),
    /// To know more about a folder of the original.
    Describe(String),
    /// To fly.
    Launch,
    /// Not to wait any longer.
    Cancel,
    /// To use the files in this folder.
    UseFolder(PathBuf),
    /// To look into all folders again, because there are other add-ons now.
    LookAgain,
    /// To take over the settings of the original.
    Import,
    /// To have a copy of the selected flight under this name.
    Keep(String),
    /// To forget all quicksaves.
    ClearQuicksaves,
    /// To see the Earth and the Moon without any files.
    FirstLight,
    /// To end the program.
    Quit,
}
// ANCHOR_END: request
// ANCHOR_END: model

// ANCHOR: show
/// Shows the open page. The answer is what somebody has asked for in this frame.
pub(crate) fn show(
    ui: &mut Ui,
    form: &mut Form,
    shelf: &Shelf,
    settings: &mut Settings,
) -> Option<Request> {
    let mut request = None;
    // The text field forgets that it had the focus when somebody presses this key.
    let enter = shelf.is_ready() && wants_to_fly(ui);
    egui::Panel::top("pages").show(ui, |ui| {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.heading("orbiter-rs");
            ui.add_space(24.0);
            for (page, name) in [
                (Page::Flights, "Flights"),
                (Page::Settings, "Settings"),
                (Page::Files, "Files"),
            ] {
                ui.selectable_value(&mut form.page, page, name);
            }
        });
        ui.add_space(4.0);
    });
    egui::Panel::bottom("actions").show(ui, |ui| {
        request = actions(ui, shelf);
    });
    let page = match form.page {
        Page::Flights => flights(ui, form, shelf),
        Page::Settings => {
            egui::CentralPanel::default()
                .show(ui, |ui| self::settings(ui, settings, shelf))
                .inner
        }
        Page::Files => {
            egui::CentralPanel::default()
                .show(ui, |ui| files(ui, form, shelf, settings))
                .inner
        }
    };
    request.or(page).or(enter.then_some(Request::Launch))
}

/// The field with the words for which somebody searches.
const SEARCH: &str = "search";

/// Whether somebody presses `Enter`, and does not end with it what is in a text field.
/// Only the field for searching is there to fly.
fn wants_to_fly(ui: &Ui) -> bool {
    let is_searching = ui.memory(|memory| memory.has_focus(SEARCH.into()));
    let is_typing = ui.text_edit_focused() && !is_searching;
    !is_typing && ui.input(|input| input.key_pressed(egui::Key::Enter))
}

/// The row at the lower edge: what is wrong, and the large button.
fn actions(ui: &mut Ui, shelf: &Shelf) -> Option<Request> {
    let mut request = None;
    ui.add_space(6.0);
    if let Some(trouble) = &shelf.trouble {
        ui.colored_label(ui.visuals().error_fg_color, trouble);
    }
    ui.horizontal(|ui| {
        if ui.button("Quit").clicked() {
            request = Some(Request::Quit);
        }
        let right = egui::Layout::right_to_left(egui::Align::Center);
        ui.with_layout(right, |ui| {
            if let Some(name) = &shelf.loading {
                if ui.button("Cancel").clicked() {
                    request = Some(Request::Cancel);
                }
                ui.label(format!("Reading {name}"));
                ui.spinner();
                return;
            }
            let text = RichText::new("Launch").text_style(TextStyle::Heading);
            let launch = ui.add_enabled(shelf.is_ready(), Button::new(text));
            if launch.clicked() {
                request = Some(Request::Launch);
            }
        });
    });
    ui.add_space(6.0);
    request
}
// ANCHOR_END: show

// ANCHOR: flights
/// The list on the left, and what the chosen flight tells about itself.
fn flights(ui: &mut Ui, form: &mut Form, shelf: &Shelf) -> Option<Request> {
    let list = egui::Panel::left("list").default_size(340.0);
    let mut request = list
        .show(ui, |ui| {
            ui.add_space(6.0);
            let search = egui::TextEdit::singleline(&mut form.search).id(SEARCH.into());
            ui.add(search.hint_text("Search").desired_width(f32::INFINITY));
            ui.add_space(6.0);
            let area = ScrollArea::vertical().auto_shrink(false);
            area.show(ui, |ui| self::list(ui, form, shelf)).inner
        })
        .inner;
    if matches!(shelf.selected, Some(Choice::Saved(_))) {
        let below = egui::Panel::bottom("keep");
        let copy = below.show(ui, |ui| keep(ui, &mut form.name)).inner;
        request = request.or(copy);
    }
    egui::CentralPanel::default().show(ui, |ui| preview(ui, shelf));
    request
}

/// Asks for a name for a flight that would be overwritten sooner or later.
/// C++: `ScenarioTab::SaveProc`.
fn keep(ui: &mut Ui, name: &mut String) -> Option<Request> {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let edit = egui::TextEdit::singleline(name).hint_text("A name of its own");
        ui.add(edit.desired_width(260.0));
        let has_name = !name.trim().is_empty();
        let copy = ui.add_enabled(has_name, Button::new("Keep a copy"));
        copy.clicked()
            .then(|| Request::Keep(name.trim().to_owned()))
    })
    .inner
}

/// All flights, or those that somebody searches for.
fn list(ui: &mut Ui, form: &mut Form, shelf: &Shelf) -> Option<Request> {
    let mut rows = Rows {
        shelf,
        request: None,
    };
    let words = form.search.to_lowercase();
    let words: Vec<_> = words.split_whitespace().collect();
    if words.is_empty() {
        if shelf.saved.scenarios.iter().any(|name| name == LAST) {
            let last = Choice::Saved(LAST.to_owned());
            rows.row(ui, last, "Continue the last flight");
        }
        if shelf.data.is_some() {
            rows.row(ui, Choice::OnlyPlanets, "The planets, without a ship");
        }
        let mut saved = shelf.saved.clone();
        saved.scenarios.retain(|name| name != LAST);
        if !saved.all().is_empty() {
            CollapsingHeader::new("Saved flights").show(ui, |ui| {
                rows.folder(ui, &saved, Choice::Saved);
                let question = if form.is_sure {
                    "Delete them, really?"
                } else {
                    "Delete quicksaves"
                };
                let has_some = saved.folders.iter().any(|it| it.name == QUICKSAVES);
                if has_some && ui.small_button(question).clicked() {
                    if form.is_sure {
                        rows.request = Some(Request::ClearQuicksaves);
                    }
                    form.is_sure = !form.is_sure;
                }
            });
        }
        rows.folder(ui, &shelf.original, Choice::Original);
        return rows.request;
    }
    let saved = shelf.saved.all().into_iter().map(Choice::Saved);
    let original = shelf.original.all().into_iter().map(Choice::Original);
    let found = saved.chain(original).filter(|choice| {
        let (Choice::Saved(path) | Choice::Original(path)) = choice else {
            return false;
        };
        let path = path.to_lowercase();
        words.iter().all(|word| path.contains(word))
    });
    let found: Vec<_> = found.collect();
    if found.is_empty() {
        ui.weak("Nothing has all these words in its name.");
    }
    // Somebody who has typed a name wants to fly with the next key.
    let is_shown = |choice: &Choice| found.contains(choice);
    if !shelf.selected.as_ref().is_some_and(is_shown) {
        rows.request = found.first().cloned().map(Request::Select);
    }
    for choice in found {
        let (Choice::Saved(path) | Choice::Original(path)) = &choice else {
            continue;
        };
        let path = path.clone();
        rows.row(ui, choice, &path);
    }
    rows.request
}

/// Draws the rows of the list, and collects what somebody wants.
struct Rows<'a> {
    shelf: &'a Shelf,
    request: Option<Request>,
}

impl Rows<'_> {
    /// The files of a folder, and the folders in it. C++: `ScenarioTab::ScanDirectory`.
    fn folder(&mut self, ui: &mut Ui, folder: &Folder, choice: fn(String) -> Choice) {
        for name in &folder.scenarios {
            self.row(ui, choice(format!("{}{name}", folder.path)), name);
        }
        for inner in &folder.folders {
            let header = CollapsingHeader::new(&inner.name).id_salt(&inner.path);
            let header = header.show(ui, |ui| self.folder(ui, inner, choice));
            if header.header_response.clicked() {
                self.request = Some(Request::Describe(inner.path.clone()));
            }
        }
    }

    // ANCHOR: row
    /// One flight. A double click launches it.
    fn row(&mut self, ui: &mut Ui, choice: Choice, name: &str) {
        let is_selected = self.shelf.selected.as_ref() == Some(&choice);
        let is_doubtful = matches!(&choice, Choice::Original(path)
            if self.shelf.doubtful.contains(path));
        let mark = if is_doubtful { "  ⚠" } else { "" };
        let row = ui.selectable_label(is_selected, format!("{name}{mark}"));
        if row.double_clicked() && is_selected {
            self.request = Some(Request::Launch);
        } else if row.clicked() && !is_selected {
            self.request = Some(Request::Select(choice));
        }
    }
    // ANCHOR_END: row
}
// ANCHOR_END: flights

/// What one can know before the start.
fn preview(ui: &mut Ui, shelf: &Shelf) {
    if let Some((name, description)) = &shelf.folder {
        ui.add_space(6.0);
        ui.heading(name);
        ui.separator();
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for paragraph in description {
                self::paragraph(ui, paragraph);
                ui.add_space(6.0);
            }
        });
        return;
    }
    let Some(choice) = &shelf.selected else {
        ui.add_space(24.0);
        ui.vertical_centered(|ui| {
            ui.weak(if shelf.data.is_some() {
                "Choose a flight on the left."
            } else {
                "The files of the original are missing. The page “Files” helps."
            });
        });
        return;
    };
    ui.add_space(6.0);
    ui.heading(choice.name());
    ui.separator();
    let preview = match &shelf.preview {
        Some(Ok(preview)) => preview,
        Some(Err(reason)) => {
            ui.colored_label(ui.visuals().error_fg_color, reason);
            return;
        }
        None => {
            ui.label("The Sun, the planets and their moons, as they are now.");
            return;
        }
    };
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        Grid::new("facts").num_columns(2).show(ui, |ui| {
            ui.weak("Begins");
            ui.label(preview.date.map_or("now".to_owned(), |date| {
                format!("{} UT", Date::from_mjd(tt_to_utc(date)))
            }));
            ui.end_row();
            ui.weak("Ship");
            ui.label(preview.ship.as_deref().unwrap_or("none"));
            ui.end_row();
        });
        for (class, support) in &preview.strangers {
            let reason = match support {
                Support::Complete => continue,
                Support::Partial(missing) => format!("flies without {missing}"),
                Support::WithoutModule => {
                    "flies, but without what only its own program could do".to_owned()
                }
                Support::Broken(flaw) => format!("has a mistake in its file, {flaw}"),
                Support::Unknown => "is unknown, and will be missing".to_owned(),
            };
            let warning = ui.visuals().warn_fg_color;
            ui.colored_label(warning, format!("⚠ The ship “{class}” {reason}."));
        }
        ui.add_space(8.0);
        for paragraph in &preview.description {
            self::paragraph(ui, paragraph);
            ui.add_space(6.0);
        }
    });
}

// ANCHOR: paragraph
/// A paragraph with words that stand out.
fn paragraph(ui: &mut Ui, paragraph: &Paragraph) {
    let style = if paragraph.is_heading {
        TextStyle::Heading
    } else {
        TextStyle::Body
    };
    let font = style.resolve(ui.style());
    let mut job = LayoutJob::default();
    for run in &paragraph.runs {
        let color = if run.is_strong || paragraph.is_heading {
            ui.visuals().strong_text_color()
        } else {
            ui.visuals().text_color()
        };
        job.append(&run.text, 0.0, TextFormat::simple(font.clone(), color));
    }
    ui.label(job);
}
// ANCHOR_END: paragraph

// ANCHOR: settings
/// The page with the settings, and a way to take over those of the original.
fn settings(ui: &mut Ui, settings: &mut Settings, shelf: &Shelf) -> Option<Request> {
    let area = ScrollArea::vertical().auto_shrink(false);
    area.show(ui, |ui| {
        settings_page(ui, settings, &shelf.devices);
        let import = Button::new("Take over from Orbiter.cfg");
        let wanted = shelf.has_old_settings && ui.add(import).clicked();
        wanted.then_some(Request::Import)
    })
    .inner
}

/// A page of switches. What they do is written beside them.
pub(crate) fn settings_page(ui: &mut Ui, settings: &mut Settings, devices: &[Device]) {
    /// In a window as wide as this there is space for two columns, in points.
    const WIDE: f32 = 900.0;
    let area = ScrollArea::vertical().auto_shrink(false);
    area.show(ui, |ui| {
        if ui.available_width() < WIDE {
            how_it_works(ui, settings);
            how_it_appears(ui, settings, devices);
        } else {
            ui.columns_const(|[left, right]| {
                how_it_works(left, settings);
                how_it_appears(right, settings, devices);
            });
        }
        ui.add_space(12.0);
        if ui.button("Default values").clicked() {
            *settings = Settings {
                folders: settings.folders.clone(),
                ..Settings::default()
            };
        }
    });
}

/// What is true in the world of the simulator, and its window.
fn how_it_works(ui: &mut Ui, settings: &mut Settings) {
    let rules = &mut settings.rules;
    section(ui, "Rules of the game", |ui| {
        ui.horizontal(|ui| {
            let model = &mut rules.flight_model;
            ui.radio_value(model, FlightModel::Complex, "Realistic ships");
            ui.radio_value(model, FlightModel::Easy, "Easy ones");
        });
        for (value, name) in [
            (&mut rules.damage, "Ships can break"),
            (&mut rules.unlimited_fuel, "Tanks stay full"),
            (&mut rules.refuel_on_pad, "Landing pads fill the tanks"),
            (
                &mut rules.strict_docking,
                "Ports catch only what comes slowly and straight",
            ),
            (&mut rules.start_paused, "Every flight begins with a pause"),
        ] {
            ui.checkbox(value, name);
        }
    });
    let physics = &mut settings.physics;
    section(ui, "Physics", |ui| {
        for (value, name) in [
            (
                &mut physics.uneven_gravity,
                "Planets pull as they are, not like perfect balls",
            ),
            (&mut physics.tides, "Gravity turns long ships"),
            (&mut physics.collisions, "Ships collide"),
            (
                &mut physics.cargo_in_place,
                "Cargo pulls where it hangs, not in the center of the ship",
            ),
            (
                &mut physics.radiation,
                "Sunlight pushes every ship, not only sails",
            ),
        ] {
            ui.checkbox(value, name);
        }
        ui.horizontal(|ui| {
            ui.label("Long steps:");
            for (value, name) in [
                (LongSteps::Encke, "Encke's method"),
                (LongSteps::Ellipse, "along an ellipse"),
                (LongSteps::Integrate, "like short ones"),
            ] {
                ui.radio_value(&mut physics.long_steps, value, name);
            }
        });
    });
    let window = &mut settings.window;
    section(ui, "Window", |ui| {
        ui.checkbox(&mut window.full_screen, "It fills the screen");
        ui.checkbox(&mut window.vsync, "Pictures wait for the screen");
    });
}

/// What the pilot sees, hears and holds in the hand.
fn how_it_appears(ui: &mut Ui, settings: &mut Settings, devices: &[Device]) {
    let view = &mut settings.view;
    section(ui, "What you see", |ui| {
        ui.checkbox(&mut view.orbits, "Orbits");
        ui.checkbox(&mut view.names, "Names");
        ui.checkbox(&mut view.planetarium, "Lines and names in the sky");
        ui.checkbox(&mut view.places, "Names of places on the ground");
    });
    let picture = &mut settings.picture;
    section(ui, "Quality of the picture", |ui| {
        ui.checkbox(&mut picture.shadows, "Shadows of ships and buildings");
        ui.checkbox(&mut picture.smooth_edges, "Smooth edges");
    });
    section(ui, "What you hear", |ui| sound(ui, &mut settings.sound));
    let stick = &mut settings.controller;
    section(ui, "Joystick", |ui| {
        ui.checkbox(&mut stick.enabled, "Listen to it");
        ui.checkbox(
            &mut stick.throttle_waits,
            "The engines wait until you move the lever",
        );
        let zone = egui::Slider::new(&mut stick.dead_zone, 0.0..=0.9);
        ui.add(zone.text("of the way does nothing").fixed_decimals(2));
        for device in devices {
            self::device(ui, device, stick);
        }
    });
}

/// The sliders of the mixer.
fn sound(ui: &mut Ui, sound: &mut Sound) {
    ui.checkbox(&mut sound.enabled, "Sound");
    ui.add_enabled_ui(sound.enabled, |ui| {
        for (volume, name) in [
            (&mut sound.volume, "Everything"),
            (&mut sound.ships, "Ships"),
            (&mut sound.cabin, "Cabin"),
            (&mut sound.voice, "Voice of the computer"),
            (&mut sound.radio, "People on the radio"),
            (&mut sound.music, "Music"),
        ] {
            let mut percent = (100.0 * *volume).round();
            let slider = egui::Slider::new(&mut percent, 0.0..=100.0).integer();
            if ui.add(slider.suffix(" %").text(name)).changed() {
                *volume = percent / 100.0;
            }
        }
        ui.checkbox(&mut sound.silent_space, "Space is silent");
        ui.checkbox(&mut sound.takes_time, "Sound needs time for its way");
        ui.horizontal(|ui| {
            ui.label("With the distance it fades");
            ui.radio_value(&mut sound.fading, Fading::Nature, "as in nature");
            ui.radio_value(&mut sound.fading, Fading::Square, "faster");
        });
    });
}

/// The axes of a joystick: where they are, and what they do.
fn device(ui: &mut Ui, device: &Device, stick: &mut Controller) {
    ui.add_space(4.0);
    ui.label(&device.name);
    if device.axes.is_empty() {
        ui.weak("Move it, and its axes appear here.");
    }
    Grid::new(&device.name).num_columns(4).show(ui, |ui| {
        for (axis, value) in &device.axes {
            ui.weak(axis);
            let part = 0.5 + 0.5 * *value as f32;
            ui.add(egui::ProgressBar::new(part).desired_width(120.0));
            let old = stick.assignment(axis);
            let mut new = old;
            let name = |role| Role::ALL.iter().find(|(other, _)| *other == role);
            egui::ComboBox::from_id_salt(axis)
                .selected_text(name(old.role).map_or("", |(_, name)| name))
                .show_ui(ui, |ui| {
                    for (role, name) in Role::ALL {
                        ui.selectable_value(&mut new.role, role, name);
                    }
                });
            let reversed = egui::Checkbox::new(&mut new.is_reversed, "reversed");
            ui.add_enabled(old.role != Role::Nothing, reversed);
            if new != old {
                stick.axes.insert(axis.clone(), new);
            }
            ui.end_row();
        }
    });
}

fn section(ui: &mut Ui, title: &str, content: impl FnOnce(&mut Ui)) {
    ui.add_space(10.0);
    ui.strong(title);
    ui.indent(title, content);
}
// ANCHOR_END: settings

// ANCHOR: files
/// Where the files are, or what to do if there are none.
fn files(
    ui: &mut Ui,
    form: &mut Form,
    shelf: &Shelf,
    settings: &mut Settings,
) -> Option<Request> {
    let mut request = None;
    let area = ScrollArea::vertical().auto_shrink(false);
    area.show(ui, |ui| {
        section(ui, "Files of the original", |ui| match &shelf.data {
            Some(folder) => {
                ui.label(folder.display().to_string());
            }
            None => {
                ui.label(
                    "This program needs the planets, ships and scenarios of the \
                     original Orbiter. The User Manual says in Chapter 2 how to get them.",
                );
                ui.label("There were none in these folders:");
                for folder in &shelf.searched {
                    ui.weak(format!("•  {}", folder.display()));
                }
            }
        });
        section(ui, "Add-ons", |ui| {
            if add_ons(ui, shelf, &mut settings.folders.without) {
                request = Some(Request::LookAgain);
            }
        });
        section(ui, "Another folder", |ui| {
            ui.label(
                "Drop the folder onto this window, or type where it is. It must contain \
                 the folders Config and Textures.",
            );
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut form.folder).desired_width(420.0));
                let is_there = !form.folder.trim().is_empty();
                let use_it = ui.add_enabled(is_there, Button::new("Use it"));
                if use_it.clicked() {
                    let folder = form.folder.trim().into();
                    request = Some(Request::UseFolder(folder));
                }
            });
        });
        section(ui, "Your own files", |ui| {
            for path in &shelf.own {
                ui.label(path.display().to_string());
            }
        });
        section(ui, "Without any files", |ui| {
            if ui.button("Show the Earth and the Moon").clicked() {
                request = Some(Request::FirstLight);
            }
        });
    });
    request
}
// ANCHOR_END: files

// ANCHOR: add_ons
/// A switch for every add-on. The answer is whether something has changed.
fn add_ons(ui: &mut Ui, shelf: &Shelf, without: &mut Vec<String>) -> bool {
    let mut has_changed = false;
    for name in &shelf.add_ons {
        let mut is_used = !without.contains(name);
        if ui.checkbox(&mut is_used, name).changed() {
            has_changed = true;
            if is_used {
                without.retain(|other| other != name);
            } else {
                without.push(name.clone());
            }
        }
    }
    if let Some(folder) = &shelf.add_on_folder {
        ui.label("Every folder in here is an add-on, if it has a folder Config, Meshes, Textures or Scenarios:");
        ui.label(folder.display().to_string());
        has_changed |= ui.button("Look again").clicked();
    }
    has_changed
}
// ANCHOR_END: add_ons

#[cfg(test)]
mod tests {
    use bevy_egui::egui::accesskit::{self, Toggled};
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};

    use super::*;

    /// The Launchpad without a window, and what somebody has asked for so far.
    struct Desk {
        form: Form,
        shelf: Shelf,
        settings: Settings,
        requests: Vec<Request>,
    }

    fn desk() -> Harness<'static, Desk> {
        let folder = |name: &str, scenarios: &[&str]| Folder {
            name: name.to_owned(),
            path: format!("{name}/"),
            scenarios: scenarios.iter().map(ToString::to_string).collect(),
            folders: Vec::new(),
        };
        let stations = folder("Stations", &["ISS", "Mir"]);
        let shelf = Shelf {
            original: Folder {
                folders: vec![stations, folder("Moon", &["Brighton Beach"])],
                ..Folder::default()
            },
            saved: Folder {
                scenarios: vec![LAST.to_owned()],
                folders: vec![folder("Quicksave", &["Mir 0001"])],
                ..Folder::default()
            },
            data: Some("/data".into()),
            ..Shelf::default()
        };
        let desk = Desk {
            form: Form::default(),
            shelf,
            settings: Settings::default(),
            requests: Vec::new(),
        };
        let app = |ui: &mut Ui, desk: &mut Desk| {
            let Desk {
                form,
                shelf,
                settings,
                requests,
            } = desk;
            let request = show(ui, form, shelf, settings);
            // What the program would do.
            if let Some(Request::Select(choice)) = &request {
                shelf.selected = Some(choice.clone());
                shelf.preview = Some(Ok(Preview::default()));
            }
            requests.extend(request);
        };
        Harness::builder()
            .with_size([1280.0, 720.0])
            .build_ui_state(app, desk)
    }

    // ANCHOR: test_click
    #[test]
    fn a_flight_is_two_clicks_away() {
        let mut desk = desk();
        // Without a choice nothing can begin.
        desk.get_by_label("Launch").click();
        desk.run();
        assert_eq!(desk.state().requests, []);

        desk.get_by_label("Continue the last flight").click();
        desk.run();
        desk.get_by_label("Launch").click();
        desk.run();
        let last = Choice::Saved(LAST.to_owned());
        assert_eq!(
            desk.state().requests,
            [Request::Select(last), Request::Launch]
        );
    }
    // ANCHOR_END: test_click

    #[test]
    fn who_searches_can_fly_with_the_next_key() {
        let mut desk = desk();
        "beach MOON".clone_into(&mut desk.state_mut().form.search);
        desk.run();
        desk.get_by_label("Moon/Brighton Beach");
        assert!(desk.query_by_label("Stations/ISS").is_none());
        desk.key_press(egui::Key::Enter);
        desk.run();
        let moon = Choice::Original("Moon/Brighton Beach".to_owned());
        assert_eq!(
            desk.state().requests,
            [Request::Select(moon), Request::Launch]
        );
    }

    #[test]
    fn who_types_a_name_does_not_fly_with_the_next_key() {
        let mut desk = desk();
        desk.get_by_label("Continue the last flight").click();
        desk.run();
        let last = Choice::Saved(LAST.to_owned());
        let selected = [Request::Select(last)];
        // The first field is the one for searching.
        let fields = desk.get_all_by_role(accesskit::Role::TextInput);
        fields.last().expect("the field for the name").click();
        desk.run();
        desk.key_press(egui::Key::Enter);
        desk.run();
        assert_eq!(desk.state().requests, selected);
        // Now nobody types any more.
        desk.key_press(egui::Key::Enter);
        desk.run();
        assert_eq!(desk.state().requests[1..], [Request::Launch]);
    }

    #[test]
    fn a_folder_opens_and_tells_what_it_is() {
        let mut desk = desk();
        assert!(desk.query_by_label("ISS").is_none());
        desk.get_by_label("Stations").click();
        desk.run();
        desk.get_by_label("ISS").click();
        desk.run();
        let iss = Choice::Original("Stations/ISS".to_owned());
        assert_eq!(
            desk.state().requests,
            [
                Request::Describe("Stations/".to_owned()),
                Request::Select(iss)
            ]
        );
    }

    // ANCHOR: test_add_ons
    #[test]
    fn an_add_on_can_stay_on_the_shelf() {
        let mut desk = desk();
        let shelf = &mut desk.state_mut().shelf;
        shelf.add_ons = vec!["Hopper".to_owned(), "Old Mars".to_owned()];
        desk.get_by_label("Files").click();
        desk.run();
        let switch = desk.get_by_label("Old Mars");
        assert_eq!(switch.accesskit_node().toggled(), Some(Toggled::True));
        switch.click();
        desk.run();
        assert_eq!(desk.state().settings.folders.without, ["Old Mars"]);
        assert_eq!(desk.state().requests, [Request::LookAgain]);
        desk.get_by_label("Old Mars").click();
        desk.run();
        assert_eq!(desk.state().settings, Settings::default());
    }
    // ANCHOR_END: test_add_ons

    #[test]
    fn a_switch_changes_a_setting() {
        let mut desk = desk();
        desk.get_by_label("Settings").click();
        desk.run();
        let switch = desk.get_by_label("Ships can break");
        assert_eq!(switch.accesskit_node().toggled(), Some(Toggled::False));
        switch.click();
        desk.get_by_label("Easy ones").click();
        desk.run();
        let text = desk.state().settings.changes();
        assert_eq!(text, "[rules]\ndamage = true\nflight-model = \"easy\"\n");
        desk.get_by_label("Default values").scroll_to_me();
        desk.run();
        desk.get_by_label("Default values").click();
        desk.run();
        assert_eq!(desk.state().settings, Settings::default());
    }

    #[test]
    fn an_axis_gets_another_role() {
        let mut desk = desk();
        let state = desk.state_mut();
        state.form.page = Page::Settings;
        state.shelf.devices = vec![Device {
            name: "A stick".to_owned(),
            axes: vec![("ABS(40)".to_owned(), 0.5)],
            ..Device::default()
        }];
        desk.run();
        desk.get_by_value("nothing").scroll_to_me();
        desk.run();
        desk.get_by_value("nothing").click();
        desk.run();
        desk.get_by_label("throttle").click();
        desk.run();
        desk.get_by_label("reversed").click();
        desk.run();
        let text = desk.state().settings.changes();
        assert_eq!(text, "[controller.axes]\n\"ABS(40)\" = \"-throttle\"\n");
    }

    #[test]
    fn a_saved_flight_can_be_kept() {
        let mut desk = desk();
        // Those of the original stay anyway.
        "ISS".clone_into(&mut desk.state_mut().form.search);
        desk.run();
        assert!(desk.query_by_label("Keep a copy").is_none());
        desk.state_mut().form.search.clear();
        desk.run();
        desk.get_by_label("Continue the last flight").click();
        desk.run();
        " Before the burn ".clone_into(&mut desk.state_mut().form.name);
        desk.run();
        desk.get_by_label("Keep a copy").click();
        desk.run();
        let keep = Request::Keep("Before the burn".to_owned());
        assert_eq!(desk.state().requests.last(), Some(&keep));
    }

    #[test]
    fn nobody_deletes_flights_by_accident() {
        let mut desk = desk();
        desk.get_by_label("Saved flights").click();
        desk.run();
        desk.get_by_label("Delete quicksaves").click();
        desk.run();
        assert_eq!(desk.state().requests, []);
        desk.get_by_label("Delete them, really?").click();
        desk.run();
        assert_eq!(desk.state().requests, [Request::ClearQuicksaves]);

        // The folder with films is not theirs.
        let folder = &mut desk.state_mut().shelf.saved.folders[0];
        "Playback".clone_into(&mut folder.name);
        desk.run();
        assert!(desk.query_by_label("Delete quicksaves").is_none());
    }

    #[test]
    fn without_files_there_is_a_way_out() {
        let mut desk = desk();
        let state = desk.state_mut();
        state.form.page = Page::Files;
        state.shelf = Shelf {
            searched: vec!["/nowhere".into()],
            trouble: Some("Something is wrong.".to_owned()),
            ..Shelf::default()
        };
        desk.run();
        desk.get_by_label_contains("/nowhere");
        desk.get_by_label("Something is wrong.");
        desk.get_by_label("Show the Earth and the Moon").click();
        desk.run();
        assert_eq!(desk.state().requests, [Request::FirstLight]);
    }
}
