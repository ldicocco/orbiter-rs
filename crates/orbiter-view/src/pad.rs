//! A numeric pad for keyboards that have none.
//!
//! New: the original needs a keyboard with a numeric pad.

use std::time::Duration;

use bevy::input::InputSystems;
use bevy::prelude::*;

// ANCHOR: layer
/// The keys under the right hand, and the keys of the pad that they are while the space
/// bar is held. Laptops of the 1990s had the pad in the same place.
const LAYER: [(KeyCode, KeyCode); 15] = [
    (KeyCode::Digit7, KeyCode::Numpad7),
    (KeyCode::Digit8, KeyCode::Numpad8),
    (KeyCode::Digit9, KeyCode::Numpad9),
    (KeyCode::KeyU, KeyCode::Numpad4),
    (KeyCode::KeyI, KeyCode::Numpad5),
    (KeyCode::KeyO, KeyCode::Numpad6),
    (KeyCode::KeyJ, KeyCode::Numpad1),
    (KeyCode::KeyK, KeyCode::Numpad2),
    (KeyCode::KeyL, KeyCode::Numpad3),
    (KeyCode::KeyM, KeyCode::Numpad0),
    (KeyCode::Period, KeyCode::NumpadDecimal),
    (KeyCode::Semicolon, KeyCode::NumpadAdd),
    (KeyCode::KeyP, KeyCode::NumpadSubtract),
    (KeyCode::Digit0, KeyCode::NumpadMultiply),
    (KeyCode::Slash, KeyCode::NumpadDivide),
];

/// The keyboard as the keymap sees it: with a numeric pad, even if there is none.
#[derive(Resource, Clone, Debug, Default)]
pub struct Keyboard(pub ButtonInput<KeyCode>);

/// Whether the letters are the pad.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pad {
    /// A short tap on the space bar holds it until the next tap.
    pub locked: bool,
    /// Since when the space bar is held, unless it has been used for something already.
    tapped: Option<Duration>,
}
// ANCHOR_END: layer

// ANCHOR: translate
/// Copies the keys, and exchanges those of the pad.
fn translate(
    time: Res<Time<Real>>,
    raw: Res<ButtonInput<KeyCode>>,
    mut pad: ResMut<Pad>,
    mut keyboard: ResMut<Keyboard>,
) {
    /// A longer press is no tap.
    const TAP: Duration = Duration::from_millis(300);
    let now = time.elapsed();
    if raw.just_pressed(KeyCode::Space) {
        pad.tapped = Some(now);
    } else if raw.get_just_pressed().next().is_some() {
        pad.tapped = None;
    }
    if raw.just_released(KeyCode::Space)
        && let Some(since) = pad.tapped.take()
        && now - since < TAP
    {
        pad.locked = !pad.locked;
    }

    let is_pad = pad.locked || raw.pressed(KeyCode::Space);
    let meant = |key: KeyCode| {
        let other = LAYER.iter().find(|(letter, _)| is_pad && *letter == key);
        other.map_or(key, |(_, other)| *other)
    };
    let held: Vec<_> = raw.get_pressed().map(|&key| meant(key)).collect();
    let Keyboard(keys) = &mut *keyboard;
    keys.clear();
    let old: Vec<_> = keys.get_pressed().copied().collect();
    for key in old.into_iter().filter(|key| !held.contains(key)) {
        keys.release(key);
    }
    for key in held {
        keys.press(key);
    }
}
// ANCHOR_END: translate

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Keyboard>()
        .init_resource::<Pad>()
        .add_systems(
            PreUpdate,
            translate
                .after(InputSystems)
                .run_if(resource_exists::<ButtonInput<KeyCode>>),
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A keyboard, and a clock that goes on by a tenth of a second for each frame.
    fn keyboard() -> App {
        let mut app = App::new();
        app.init_resource::<Time<Real>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Keyboard>()
            .init_resource::<Pad>()
            .add_systems(Update, translate);
        app
    }

    fn frame(app: &mut App, change: impl FnOnce(&mut ButtonInput<KeyCode>)) {
        let mut raw = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        raw.clear();
        change(&mut raw);
        let mut time = app.world_mut().resource_mut::<Time<Real>>();
        time.advance_by(Duration::from_millis(100));
        app.update();
    }

    fn holds(app: &App, key: KeyCode) -> bool {
        app.world().resource::<Keyboard>().0.pressed(key)
    }

    // ANCHOR: test_pad
    #[test]
    fn the_space_bar_turns_letters_into_a_pad() {
        use KeyCode::{KeyK, Numpad2, Space};
        let mut app = keyboard();
        frame(&mut app, |keys| keys.press(KeyK));
        assert!(holds(&app, KeyK) && !holds(&app, Numpad2));
        frame(&mut app, |keys| keys.press(Space));
        assert!(!holds(&app, KeyK) && holds(&app, Numpad2));
        frame(&mut app, |keys| keys.release(Space));
        // This was a tap, and the pad stays until the next one.
        assert!(holds(&app, Numpad2));
        frame(&mut app, |keys| keys.press(Space));
        frame(&mut app, |keys| keys.release(Space));
        assert!(holds(&app, KeyK) && !holds(&app, Numpad2));
    }
    // ANCHOR_END: test_pad

    #[test]
    fn a_space_bar_that_was_used_is_no_tap() {
        use KeyCode::{KeyK, Numpad2, Space};
        let mut app = keyboard();
        frame(&mut app, |keys| keys.press(Space));
        frame(&mut app, |keys| keys.press(KeyK));
        assert!(holds(&app, Numpad2));
        frame(&mut app, |keys| keys.release(Space));
        assert!(holds(&app, KeyK));
        assert!(!app.world().resource::<Pad>().locked);
    }
}
