//! The window with all keys.
//!
//! New: the original shows its help files here.

use bevy::prelude::*;
use bevy_egui::egui::{Grid, ScrollArea, TextEdit, Ui};
use orbiter_view::input::{Chord, Keymap};

use super::Window;
use crate::control::Wish;

// ANCHOR: keys
/// What the keys do, with the names of the file `keymap.cfg`.
#[derive(Default)]
pub(super) struct Keys {
    search: String,
}

impl Window for Keys {
    fn size(&self) -> [f32; 2] {
        [340.0, 460.0]
    }

    fn show(&mut self, ui: &mut Ui, world: &World) -> Option<Wish> {
        let search = TextEdit::singleline(&mut self.search).hint_text("Search");
        ui.add(search.desired_width(f32::INFINITY));
        let wanted = self.search.to_lowercase();
        let keymap = world.get_resource::<Keymap>();
        let lines = keymap.into_iter().flat_map(Keymap::lines);
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            Grid::new("keys")
                .num_columns(2)
                .striped(true)
                .show(ui, |ui| {
                    for (name, chord) in lines {
                        let name = words(name);
                        let key = chord.map_or("–".to_owned(), spoken);
                        let line = format!("{name} {key}").to_lowercase();
                        if line.contains(&wanted) {
                            ui.label(name);
                            ui.monospace(key);
                            ui.end_row();
                        }
                    }
                });
        });
        None
    }
}

/// `TrackCamRotateLeft` as `Track cam rotate left`.
fn words(name: &str) -> String {
    let mut words = String::with_capacity(name.len() + 8);
    let mut letters = name.chars().peekable();
    let mut before = ' ';
    while let Some(letter) = letters.next() {
        // A new word begins with a capital, but not inside of `RCS`.
        let next_is_small = letters.peek().is_some_and(|next| next.is_lowercase());
        let is_first =
            letter.is_uppercase() && (before.is_lowercase() || next_is_small);
        if is_first && !words.is_empty() {
            words.push(' ');
        }
        if is_first && next_is_small && !words.is_empty() {
            words.extend(letter.to_lowercase());
        } else {
            words.push(letter);
        }
        before = letter;
    }
    words
}

/// A key as people say it: `Ctrl+F1`, and not `F1 CTRL` as in the file.
pub(super) fn spoken(chord: Chord) -> String {
    let text = chord.to_string();
    let mut parts = text.split(' ');
    let key = parts.next().unwrap_or_default();
    let modifiers = parts.map(|word| {
        let (first, rest) = word.split_at(1);
        first.to_owned() + &rest.to_lowercase()
    });
    let all: Vec<_> = modifiers.chain([key.to_owned()]).collect();
    all.join("+")
}
// ANCHOR_END: keys

#[cfg(test)]
mod tests {
    use orbiter_view::input::{Action, Tool};

    use super::*;

    #[test]
    fn names_become_words() {
        for (name, expected) in [
            ("TrackCamRotateLeft", "Track cam rotate left"),
            ("RCSPitchUp", "RCS pitch up"),
            ("LPRCSUp", "LPRCS up"),
            ("HUD", "HUD"),
            ("HUDMode", "HUD mode"),
            ("Clamp1", "Clamp1"),
        ] {
            assert_eq!(words(name), expected);
        }
        let key = Keymap::default().key(Action::Open(Tool::Camera));
        assert_eq!(key.map(spoken).as_deref(), Some("Ctrl+F1"));
    }
}
