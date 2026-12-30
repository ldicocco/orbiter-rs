//! A numeric pad for keyboards that have none, and keys that nobody presses.
//!
//! New: the original needs a keyboard with a numeric pad.

use std::collections::VecDeque;
use std::time::Duration;

use bevy::input::InputSystems;
use bevy::prelude::*;
use orbiter_sim::session::FlightResources;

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
/// Whether somebody types in a window, so that no key is meant for the ship.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeysAreTaken(pub bool);

/// Copies the keys, and exchanges those of the pad.
fn translate(
    time: Res<Time<Real>>,
    raw: Res<ButtonInput<KeyCode>>,
    taken: Res<KeysAreTaken>,
    ghost: Res<Ghost>,
    mut pad: ResMut<Pad>,
    mut keyboard: ResMut<Keyboard>,
) {
    /// A longer press is no tap.
    const TAP: Duration = Duration::from_millis(300);
    let now = time.elapsed();
    let ctrl = [KeyCode::ControlLeft, KeyCode::ControlRight];
    // Together with `Ctrl` it is a key like all others.
    if raw.just_pressed(KeyCode::Space) && !raw.any_pressed(ctrl) && !taken.0 {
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
    let held = raw.get_pressed().filter(|_| !taken.0);
    let held = held.filter(|key| !ghost.held.contains(key));
    let held = held.map(|&key| meant(key));
    let held: Vec<_> = held.chain(ghost.held.iter().copied()).collect();
    let Keyboard(keys) = &mut *keyboard;
    keys.clear();
    let old: Vec<_> = keys.get_pressed().copied().collect();
    let is_over = |key: &KeyCode| ghost.held.contains(key) || !held.contains(key);
    for key in old.into_iter().filter(is_over) {
        keys.release(key);
    }
    for key in held {
        keys.press(key);
    }
}
// ANCHOR_END: translate

// ANCHOR: ghost
/// Keys that a program presses, and no hand.
#[derive(Resource, Clone, Debug, Default)]
pub struct Ghost {
    /// What it presses next: a key, and those that it holds meanwhile.
    pub next: VecDeque<Vec<KeyCode>>,
    /// What it presses in this frame.
    held: Vec<KeyCode>,
}

/// Presses the next keys for the length of one frame. The same key in every frame is
/// pressed again and again, and not held.
fn haunt(mut ghost: ResMut<Ghost>, mut raw: ResMut<ButtonInput<KeyCode>>) {
    let next = ghost.next.pop_front().unwrap_or_default();
    for key in std::mem::replace(&mut ghost.held, next) {
        raw.release(key);
    }
    for &key in &ghost.held {
        raw.press(key);
    }
}
// ANCHOR_END: ghost

/// The systems that know which keys are down. They come after those of Bevy.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Keys;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Keyboard>()
        .init_resource::<KeysAreTaken>()
        .init_flight_resource::<Pad>()
        .init_flight_resource::<Ghost>()
        .add_systems(
            PreUpdate,
            (
                haunt.run_if(|ghost: Res<Ghost>| {
                    !(ghost.next.is_empty() && ghost.held.is_empty())
                }),
                translate,
            )
                .chain()
                .in_set(Keys)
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
            .init_resource::<KeysAreTaken>()
            .init_resource::<Ghost>()
            .add_systems(Update, (haunt, translate).chain());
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

    // ANCHOR: test_taken
    #[test]
    fn who_types_does_not_fly() {
        use KeyCode::{ControlLeft, KeyK, Space};
        let mut app = keyboard();
        frame(&mut app, |keys| keys.press(KeyK));
        assert!(holds(&app, KeyK));
        app.insert_resource(KeysAreTaken(true));
        // A key that was held before is let go.
        frame(&mut app, |keys| keys.press(Space));
        assert!(!holds(&app, KeyK) && !holds(&app, Space));
        frame(&mut app, |keys| keys.release(Space));
        assert!(!app.world().resource::<Pad>().locked);
        app.insert_resource(KeysAreTaken(false));
        frame(&mut app, |keys| keys.press(ControlLeft));
        frame(&mut app, |keys| keys.press(Space));
        frame(&mut app, |keys| keys.release(Space));
        assert!(!app.world().resource::<Pad>().locked, "this opens a window");
    }
    // ANCHOR_END: test_taken

    // ANCHOR: test_ghost
    #[test]
    fn a_ghost_presses_keys_for_one_frame() {
        use KeyCode::{KeyL, Numpad3, ShiftLeft, Space};
        let mut app = keyboard();
        // Neither the pad nor somebody who types is in its way.
        app.insert_resource(KeysAreTaken(true));
        frame(&mut app, |keys| keys.press(Space));
        let mut ghost = app.world_mut().resource_mut::<Ghost>();
        ghost.next.extend([vec![ShiftLeft, KeyL], vec![KeyL]]);
        frame(&mut app, |_| {});
        assert!(holds(&app, ShiftLeft) && holds(&app, KeyL));
        assert!(!holds(&app, Numpad3));
        let is_new = |app: &App| {
            let Keyboard(keys) = app.world().resource();
            keys.just_pressed(KeyL)
        };
        assert!(is_new(&app));
        frame(&mut app, |_| {});
        assert!(is_new(&app), "the same key again");
        assert!(!holds(&app, ShiftLeft));
        frame(&mut app, |_| {});
        assert!(!holds(&app, KeyL));
    }
    // ANCHOR_END: test_ghost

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
