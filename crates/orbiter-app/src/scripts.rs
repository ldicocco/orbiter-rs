//! What scripts need from the program with the window: a terminal, texts over the picture,
//! keys, and the camera.
//!
//! Port of: Src/Plugin/LuaConsole/LuaConsole.cpp,
//!   Src/Plugin/LuaConsole/ConsoleInterpreter.cpp
//! Not ported: a menu that a script opens

use std::mem;
use std::sync::LazyLock;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy_egui::egui::text::{CCursor, CCursorRange};
use bevy_egui::egui::text_edit::TextEditState;
use bevy_egui::egui::{self, Id, Key, KeyboardShortcut, Modifiers, Ui};
use orbiter_core::camera::Aperture;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_script::helm::{self, Used};
use orbiter_script::requests::{
    DebugLine, Interior, Keyboard, Lens, Request, Requests,
};
use orbiter_script::scripts::{all, answer, open_for, run};
use orbiter_script::{Note, Script};
use orbiter_sim::pilot::Focus;
use orbiter_sim::session::{BeginFlight, OfFlight};
use orbiter_sim::ships::Ship;
use orbiter_sim::{State, loading};
use orbiter_view::camera::{CurrentView, Observer};
use orbiter_view::input::key_named;
use orbiter_view::pad::{self, Ghost};
use orbiter_view::panels::{self, Deck};

use crate::control::{Fly, Paused, Wish, board, grant, tell};
use crate::extensions::AddWindow;
use crate::films::written;
use crate::stage::Stage;
use crate::work::{self, Work};

// ANCHOR: terminal
/// The window in which somebody types what a script shall do. C++: `LuaConsole`.
#[derive(Debug, Default)]
struct Terminal {
    /// The script that gets the lines.
    script: Option<Entity>,
    line: String,
    /// What somebody has typed before. C++: `history`.
    history: Vec<String>,
    /// The place in it, counted from its end. Zero is a new line.
    back: usize,
}

impl Terminal {
    fn show(&mut self, ui: &mut Ui, world: &mut World) {
        ui.set_width(500.0);
        let script = self.choose(ui, world);
        ui.separator();
        let lines = world.get::<Script>(script).into_iter();
        let area = egui::ScrollArea::vertical().stick_to_bottom(true);
        area.auto_shrink(false).max_height(300.0).show(ui, |ui| {
            for line in lines.flat_map(|script| &script.lines) {
                let text = egui::RichText::new(&line.text).monospace();
                ui.label(match line.is_error {
                    true => text.color(ui.visuals().error_fg_color),
                    false => text,
                });
            }
        });
        ui.separator();
        if let Some(line) = self.read(ui)
            && let Some(mut script) = world.get_mut::<Script>(script)
        {
            script.enter(&line);
        }
    }

    /// The field for the next line. The answer is what somebody has finished.
    fn read(&mut self, ui: &mut Ui) -> Option<String> {
        let id = Id::new("the next line of a script");
        let has_focus = ui.memory(|memory| memory.has_focus(id));
        let is_pressed = |key| {
            let consume =
                |input: &mut egui::InputState| input.consume_key(Modifiers::NONE, key);
            has_focus && ui.input_mut(consume)
        };
        let is_done = is_pressed(Key::Enter) && !self.line.trim().is_empty();
        // In a text of several lines, the arrows move the cursor.
        if !self.line.contains('\n') {
            let [up, down] = [Key::ArrowUp, Key::ArrowDown].map(is_pressed);
            let back = match (up, down) {
                (true, _) => (self.back + 1).min(self.history.len()),
                (_, true) => self.back.saturating_sub(1),
                _ => self.back,
            };
            if back != self.back {
                self.turn_to(back);
                // Somebody will want to change its end.
                let end = CCursor::new(self.line.chars().count());
                let mut state = TextEditState::load(ui.ctx(), id).unwrap_or_default();
                state.cursor.set_char_range(Some(CCursorRange::one(end)));
                state.store(ui.ctx(), id);
            }
        }
        let field = egui::TextEdit::multiline(&mut self.line)
            .id(id)
            .code_editor()
            .hint_text("A line of Lua. The arrows bring back what you have typed.")
            .return_key(KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter))
            .desired_rows(1)
            .desired_width(f32::INFINITY);
        ui.add(field);
        let line = is_done.then(|| mem::take(&mut self.line))?;
        self.history.push(line.clone());
        self.back = 0;
        Some(line)
    }

    /// Goes to a place in the history. C++: `HistoryPrev`, `HistoryNext`.
    fn turn_to(&mut self, back: usize) {
        self.back = back;
        let place = self.history.len().checked_sub(back);
        let line = place.and_then(|place| self.history.get(place));
        self.line = line.cloned().unwrap_or_default();
    }
}
// ANCHOR_END: terminal

impl Terminal {
    /// Shows all scripts, and which of them gets the lines. If there is none, it opens one.
    fn choose(&mut self, ui: &mut Ui, world: &mut World) -> Entity {
        let scripts = all(world);
        let script = self.script.filter(|script| scripts.contains(script));
        let mut script = script.unwrap_or_else(|| free(world));
        ui.horizontal(|ui| {
            for entity in all(world) {
                let Some(it) = world.get::<Script>(entity) else {
                    continue;
                };
                let mark = if it.is_busy() { "…" } else { "" };
                let name = format!("{}{mark}", it.name);
                ui.selectable_value(&mut script, entity, name);
            }
            ui.separator();
            if ui.button("New").clicked() {
                script = another(world);
            }
            let mut file = None;
            ui.menu_button("Run", |ui| {
                if let Some(orbiter) = loading::installation(world) {
                    file = files(ui, orbiter, "Script");
                }
            });
            if let Some(file) = file {
                script = run(world, &file);
            }
            // The script of a ship stays with its ship.
            let can_end = world.get::<Ship>(script).is_none();
            let end = ui.add_enabled(can_end, egui::Button::new("End"));
            if end.clicked() {
                world.despawn(script);
            }
        });
        self.script = Some(script);
        script
    }
}

/// The first terminal in which nothing is going on, or a new one. A script of the scenario
/// may work for a long time, and that of a ship has another task.
fn free(world: &mut World) -> Entity {
    let scripts = all(world);
    let is_free = |script: &Entity| {
        let is_busy = world.get::<Script>(*script).is_some_and(Script::is_busy);
        !is_busy && world.get::<Ship>(*script).is_none()
    };
    let script = scripts.into_iter().find(is_free);
    script.unwrap_or_else(|| another(world))
}

/// A new terminal, with a name that no other one has.
fn another(world: &mut World) -> Entity {
    let mut scripts = world.query::<&Script>();
    let names: Vec<_> = scripts.iter(world).map(|script| &script.name).collect();
    let numbers = (2..).map(|number| format!("Terminal {number}"));
    let mut wanted = std::iter::once("Terminal".to_owned()).chain(numbers);
    let name = wanted.find(|name| !names.contains(&name));
    let ship = world.get_resource::<Focus>().and_then(|focus| focus.0);
    open_for(world, &name.unwrap_or_default(), ship)
}

/// Enters a line in a free terminal.
#[cfg(feature = "screenshots")]
pub(crate) fn enter(world: &mut World, line: &str) {
    let script = free(world);
    if let Some(mut script) = world.get_mut::<Script>(script) {
        script.enter(line);
    }
}

/// A menu with the scripts in a folder, and in all folders in it. The answer is the name of
/// one as `run` knows it.
fn files(ui: &mut Ui, orbiter: &Installation, folder: &str) -> Option<String> {
    let mut chosen = None;
    for name in orbiter.folders(folder) {
        let inner = format!("{folder}/{name}");
        let is_empty = orbiter.names(&inner, "lua").is_empty();
        if is_empty && orbiter.folders(&inner).is_empty() {
            continue;
        }
        let answer = ui.menu_button(name, |ui| files(ui, orbiter, &inner));
        chosen = chosen.or(answer.inner.flatten());
    }
    for name in orbiter.names(folder, "lua") {
        if ui.button(&name).clicked() {
            let path = format!("{folder}/{name}");
            chosen = path.strip_prefix("Script/").map(str::to_owned);
        }
    }
    chosen
}

// ANCHOR: obey
/// Does what scripts want from this program.
fn obey(world: &mut World) {
    for request in world.resource_mut::<Requests>().take() {
        match request {
            Request::View(preset) => work::look(world, preset.0),
            Request::LookAt {
                target,
                from_outside,
            } => look_at(world, target, from_outside),
            Request::Aperture(angle) => {
                world.resource_mut::<Observer>().aperture = Aperture::new(angle);
            }
            Request::Key { key, with } => {
                let keys = with.into_iter().chain([key]).filter_map(code);
                let keys = keys.collect();
                world.resource_mut::<Ghost>().next.push_back(keys);
            }
            Request::Pause(is_paused) => world.insert_resource(Paused(is_paused)),
            Request::Notice(text) => tell(world, text),
            Request::Save(name) => work::carry_out(world, Work::SaveAs(name)),
        }
    }
}

/// C++: `oapiCameraAttach`.
fn look_at(world: &mut World, target: Entity, from_outside: Option<bool>) {
    let mut observer = world.resource_mut::<Observer>();
    let is_inside = observer.cockpit().is_some();
    if from_outside.unwrap_or(!is_inside) {
        observer.stand_up();
        grant(world, Wish::Visit(target));
    } else {
        observer.sit_down(target);
        board(world, target);
    }
}
// ANCHOR_END: obey

// ANCHOR: lens
/// Tells the scripts where the camera is.
fn focus(world: &mut World) {
    let window = world
        .query_filtered::<&Window, With<PrimaryWindow>>()
        .single(world);
    let size = window.map_or([0; 2], |it| [it.physical_width(), it.physical_height()]);
    let observer = world.resource::<Observer>();
    let CurrentView(view) = *world.resource::<CurrentView>();
    let target = observer.target();
    let center = target.and_then(|target| world.get::<State>(target));
    let lens = Lens {
        target,
        position: view.position + center.map_or(DVec3::ZERO, |state| state.position),
        direction: view.attitude * DVec3::Z,
        aperture: observer.aperture.half_angle(),
        is_inside: observer.cockpit().is_some(),
        interior: match world.resource::<Deck>().interior {
            panels::Interior::Glass => Interior::Glass,
            panels::Interior::Panel(_) => Interior::Panel,
            panels::Interior::Room(_) => Interior::Room,
        },
        size,
    };
    world.insert_resource(lens);
}
// ANCHOR_END: lens

// ANCHOR: keys
/// The numbers of DirectInput and the keys of Bevy, by their names.
static KEYS: LazyLock<Vec<(u32, KeyCode)>> = LazyLock::new(|| {
    let keys = Keyboard::keys().filter_map(|(name, number)| {
        let key = match name {
            "ESCAPE" => KeyCode::Escape,
            "LCONTROL" => KeyCode::ControlLeft,
            "RCONTROL" => KeyCode::ControlRight,
            "LSHIFT" => KeyCode::ShiftLeft,
            "RSHIFT" => KeyCode::ShiftRight,
            "LALT" => KeyCode::AltLeft,
            "RALT" => KeyCode::AltRight,
            "PRIOR" => KeyCode::PageUp,
            "NEXT" => KeyCode::PageDown,
            "PAUSE" => KeyCode::Pause,
            name => key_named(name)?,
        };
        Some((number, key))
    });
    keys.collect()
});

fn code(number: u32) -> Option<KeyCode> {
    let key = KEYS.iter().find(|(other, _)| *other == number);
    key.map(|(_, key)| *key)
}

fn number(key: KeyCode) -> Option<u32> {
    let number = KEYS.iter().find(|(_, other)| *other == key);
    number.map(|(number, _)| *number)
}

/// Offers all keys to the script of the ship, before anybody else reads them.
fn offer_keys(world: &mut World, mut hidden: Local<Vec<KeyCode>>) {
    let pad::Keyboard(keys) = &mut *world.resource_mut::<pad::Keyboard>();
    // Those that were hidden in the last frame have not just gone down.
    for key in hidden.drain(..) {
        keys.clear_just_pressed(key);
    }
    let numbers = |key: &KeyCode| number(*key);
    let keyboard = Keyboard {
        held: keys.get_pressed().filter_map(numbers).collect(),
        pressed: keys.get_just_pressed().filter_map(numbers).collect(),
        released: keys.get_just_released().filter_map(numbers).collect(),
    };
    world.insert_resource(keyboard);
    let Used { moved, held } = helm::offer_keys(world);
    let pad::Keyboard(keys) = &mut *world.resource_mut::<pad::Keyboard>();
    for key in moved.into_iter().filter_map(code) {
        keys.clear_just_pressed(key);
    }
    for key in held.into_iter().filter_map(code) {
        keys.reset(key);
        hidden.push(key);
    }
}
// ANCHOR_END: keys

/// Shows what scripts have written over the picture. C++: `oapiCreateAnnotation`.
fn write_notes(notes: Query<(Entity, &Note), Changed<Note>>, mut commands: Commands) {
    for (entity, Note(caption)) in &notes {
        commands.entity(entity).insert(written(caption));
    }
}

/// The line at the lower edge.
#[derive(Component)]
struct DebugText;

fn build(mut commands: Commands) {
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(8),
        bottom: px(4),
        ..default()
    };
    let font = TextFont {
        font_size: FontSize::Px(14.0),
        ..default()
    };
    commands.spawn((DebugText, OfFlight, Text::default(), font, node));
}

fn write_debug_line(
    line: Res<DebugLine>,
    mut text: Single<&mut Text, With<DebugText>>,
) {
    text.set_if_neq(Text(line.0.clone()));
}

// ANCHOR: plugin
pub(crate) fn plugin(app: &mut App) {
    let mut terminal = Terminal::default();
    let about = "Runs scripts, and gives orders in Lua.";
    app.add_window("Terminal", about, move |ui, world| terminal.show(ui, world))
        .add_systems(BeginFlight, build)
        .add_systems(
            PreUpdate,
            offer_keys.after(pad::Keys).run_if(in_state(Stage::Flight)),
        )
        .add_systems(
            Update,
            (
                focus.before(Fly),
                (
                    answer.run_if(resource_equals(Paused(true))),
                    obey,
                    write_notes,
                    write_debug_line,
                )
                    .chain()
                    .after(Fly),
            )
                .run_if(in_state(Stage::Flight)),
        );
}
// ANCHOR_END: plugin
