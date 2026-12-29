//! What the pilot wants, apart from the keys that say it.
//!
//! Port of: Src/Orbiter/Keymap.cpp, Src/Orbiter/Keymap.h
//! Not ported: the actions that need a ship, a cockpit or a dialog; reading and writing the
//!   file `keymap.cfg` (Volume 2)

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

// ANCHOR: action
/// Something that a key can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    /// Moves the camera around its target. C++: `OAPI_LKEY_TrackRotateLeft`.
    RotateLeft,
    /// C++: `OAPI_LKEY_TrackRotateRight`.
    RotateRight,
    /// C++: `OAPI_LKEY_TrackRotateUp`.
    RotateUp,
    /// C++: `OAPI_LKEY_TrackRotateDown`.
    RotateDown,
    /// Turns a camera that stands on the ground. C++: `OAPI_LKEY_GroundTiltLeft`.
    TiltLeft,
    /// C++: `OAPI_LKEY_GroundTiltRight`.
    TiltRight,
    /// C++: `OAPI_LKEY_GroundTiltUp`.
    TiltUp,
    /// C++: `OAPI_LKEY_GroundTiltDown`.
    TiltDown,
    /// Closer to the target. C++: `OAPI_LKEY_TrackAdvance`.
    Advance,
    /// Away from it. C++: `OAPI_LKEY_TrackRetreat`.
    Retreat,
    /// The next way to follow a target. C++: `OAPI_LKEY_ToggleTrackMode`.
    NextTrackMode,
    /// A larger field of view. C++: `OAPI_LKEY_IncFOV`.
    WidenView,
    /// A smaller one. C++: `OAPI_LKEY_DecFOV`.
    NarrowView,
    /// C++: `OAPI_LKEY_StepIncFOV`.
    WidenViewByStep,
    /// C++: `OAPI_LKEY_StepDecFOV`.
    NarrowViewByStep,
    /// Ten times faster. C++: `OAPI_LKEY_IncSimSpeed`.
    Faster,
    /// Ten times slower. C++: `OAPI_LKEY_DecSimSpeed`.
    Slower,
    /// C++: `OAPI_LKEY_Pause`.
    Pause,
    /// Lines and names in the sky. C++: `OAPI_LKEY_TogglePlanetarium`.
    Planetarium,
}

// ANCHOR: chord
/// A key, together with `Ctrl` or without it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chord {
    /// The key, by its place on the keyboard.
    pub key: KeyCode,
    /// Whether `Ctrl` belongs to it.
    pub ctrl: bool,
}
// ANCHOR_END: chord
// ANCHOR_END: action

// ANCHOR: keymap
/// Which key does what.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct Keymap(pub Vec<(Action, Chord)>);

/// The keys of the original. C++: `Keymap::SetDefault`.
impl Default for Keymap {
    fn default() -> Self {
        use Action::*;
        use KeyCode::*;
        let alone = |key| Chord { key, ctrl: false };
        let ctrl = |key| Chord { key, ctrl: true };
        Self(vec![
            (RotateLeft, ctrl(ArrowLeft)),
            (RotateRight, ctrl(ArrowRight)),
            (RotateUp, ctrl(ArrowUp)),
            (RotateDown, ctrl(ArrowDown)),
            (TiltLeft, alone(ArrowLeft)),
            (TiltRight, alone(ArrowRight)),
            (TiltUp, alone(ArrowUp)),
            (TiltDown, alone(ArrowDown)),
            (Advance, alone(PageDown)),
            (Retreat, alone(PageUp)),
            (NextTrackMode, alone(F2)),
            (WidenView, alone(KeyX)),
            (NarrowView, alone(KeyZ)),
            (WidenViewByStep, ctrl(KeyX)),
            (NarrowViewByStep, ctrl(KeyZ)),
            (Faster, alone(KeyT)),
            (Slower, alone(KeyR)),
            (Action::Pause, ctrl(KeyP)),
            (Planetarium, alone(F9)),
        ])
    }
}

impl Keymap {
    fn chords(&self, action: Action) -> impl Iterator<Item = Chord> {
        let entries = self.0.iter().filter(move |(other, _)| *other == action);
        entries.map(|(_, chord)| *chord)
    }

    // ANCHOR: holds
    /// Whether a key for this action is held down.
    fn holds(&self, keys: &ButtonInput<KeyCode>, action: Action) -> bool {
        self.chords(action)
            .any(|chord| keys.pressed(chord.key) && chord.ctrl == is_ctrl(keys))
    }
    // ANCHOR_END: holds

    /// Whether a key for this action has just been pressed.
    fn presses(&self, keys: &ButtonInput<KeyCode>, action: Action) -> bool {
        self.chords(action)
            .any(|chord| keys.just_pressed(chord.key) && chord.ctrl == is_ctrl(keys))
    }

    // ANCHOR: balance
    /// -1, 0 or 1 for a pair of opposite actions.
    fn balance(&self, keys: &ButtonInput<KeyCode>, [minus, plus]: [Action; 2]) -> f64 {
        let held = |action| f64::from(u8::from(self.holds(keys, action)));
        held(plus) - held(minus)
    }
    // ANCHOR_END: balance
}

/// The keys and what they mean, for systems that ask for actions.
#[derive(SystemParam)]
pub struct Controls<'w> {
    keymap: Res<'w, Keymap>,
    keys: Res<'w, ButtonInput<KeyCode>>,
}

impl Controls<'_> {
    /// Whether this has just been asked for.
    pub fn asks_for(&self, action: Action) -> bool {
        self.keymap.presses(&self.keys, action)
    }

    /// -1, 0 or 1 for a pair of opposite actions, as long as their keys are held.
    pub fn balance(&self, pair: [Action; 2]) -> f64 {
        self.keymap.balance(&self.keys, pair)
    }
}

fn is_ctrl(keys: &ButtonInput<KeyCode>) -> bool {
    keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight])
}
// ANCHOR_END: keymap

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctrl_makes_another_key() {
        let keymap = Keymap::default();
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyX);
        assert!(keymap.presses(&keys, Action::WidenView));
        assert!(!keymap.presses(&keys, Action::WidenViewByStep));
        keys.press(KeyCode::ControlRight);
        assert!(!keymap.holds(&keys, Action::WidenView));
        assert!(keymap.holds(&keys, Action::WidenViewByStep));
    }

    #[test]
    fn opposite_keys_cancel_each_other() {
        let keymap = Keymap::default();
        let pair = [Action::Advance, Action::Retreat];
        let mut keys = ButtonInput::default();
        assert_eq!(keymap.balance(&keys, pair), 0.0);
        keys.press(KeyCode::PageUp);
        assert_eq!(keymap.balance(&keys, pair), 1.0);
        keys.press(KeyCode::PageDown);
        assert_eq!(keymap.balance(&keys, pair), 0.0);
    }

    #[test]
    fn no_key_does_two_things() {
        let Keymap(entries) = Keymap::default();
        for (index, (_, chord)) in entries.iter().enumerate() {
            assert!(entries[..index].iter().all(|(_, other)| other != chord));
        }
    }
}
