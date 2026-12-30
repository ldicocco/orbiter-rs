//! What the pilot wants, apart from the keys that say it.
//!
//! Port of: Src/Orbiter/Keymap.cpp, Src/Orbiter/Keymap.h
//! Not ported: writing the file `keymap.cfg` when the program ends

use std::fmt;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use orbiter_core::autopilot::Direction;
use orbiter_core::config::Config;
use orbiter_core::vessel::{Device, Group};
use orbiter_sim::animations::Turn;
use orbiter_sim::autopilots::Program;
use orbiter_sim::orders::Order;
use orbiter_sim::pilot::{Control, Lever, Wheel};

use crate::pad::Keyboard;

// ANCHOR: tool
/// A window over the scene. C++: the classes that begin with `Dlg`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tool {
    /// The ships, to change to another one. C++: `DlgFocus`.
    Ships,
    /// Where the camera is, and what it looks at. C++: `DlgCamera`.
    Camera,
    /// How fast the time goes, and which date it is. C++: `DlgTacc`.
    Time,
    /// What is known about a ship, a body or a base. C++: `DlgInfo`.
    Facts,
    /// A large map of a planet. C++: `DlgMap`.
    Map,
    /// The settings that count at once. C++: `DlgOptions`.
    Settings,
    /// Lines, names and arrows in the scene.
    Helpers,
    /// The devices of the ship. C++: the dialogs of the ships.
    Controls,
    /// Tools that not every flight needs. C++: `DlgFunction`.
    Functions,
    /// Changes the ships of the scenario. C++: `ScnEditor`.
    Editor,
    /// How long the last frames have taken. C++: `Framerate`.
    Meter,
    /// Records the flight, and shows recordings. C++: `DlgRecorder`.
    Recorder,
    /// Saves what the camera sees. C++: `DlgCapture`.
    Pictures,
    /// Saves the flight under a name.
    Save,
    /// What the keys do. C++: `DlgHelp`.
    Keys,
    /// A window of a plugin, with its title. C++: `oapiRegisterCustomCmd`.
    Own(&'static str),
}

/// The title of the window.
impl fmt::Display for Tool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Self::Ships => "Ships",
            Self::Camera => "Camera",
            Self::Time => "Time",
            Self::Facts => "Object information",
            Self::Map => "Map",
            Self::Settings => "Settings",
            Self::Helpers => "Visual helpers",
            Self::Controls => "Ship controls",
            Self::Functions => "Functions",
            Self::Editor => "Scenario editor",
            Self::Meter => "Performance meter",
            Self::Recorder => "Recorder",
            Self::Pictures => "Pictures",
            Self::Save => "Save",
            Self::Keys => "Keys",
            Self::Own(title) => title,
        })
    }
}
// ANCHOR_END: tool

// ANCHOR: action
/// Something that a key can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    /// Flies the ship, as long as the key is held.
    Hold(Control),
    /// The same with a tenth of the force.
    HoldGently(Control),
    /// Something that the ship does at once, such as opening its landing gear.
    Ship(Order),
    /// Shows the menu, or hides it. C++: `OAPI_LKEY_MainMenu`.
    Menu,
    /// Opens a window, or closes it. C++: `OAPI_LKEY_DlgCamera` and others.
    Open(Tool),
    /// Back to the ship before. C++: `OAPI_LKEY_SelectPrevVessel`.
    PreviousShip,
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
    /// Turns the head of the pilot. C++: `OAPI_LKEY_CockpitRotateLeft`.
    LookLeft,
    /// C++: `OAPI_LKEY_CockpitRotateRight`.
    LookRight,
    /// C++: `OAPI_LKEY_CockpitRotateUp`.
    LookUp,
    /// C++: `OAPI_LKEY_CockpitRotateDown`.
    LookDown,
    /// The head straight again. C++: `OAPI_LKEY_CockpitResetCam`.
    LookAhead,
    /// In a virtual cockpit: to the instruments. C++: `OAPI_LKEY_CockpitLeanForward`.
    LeanForward,
    /// To the window on the left. C++: `OAPI_LKEY_CockpitLeanLeft`.
    LeanLeft,
    /// To that on the right. C++: `OAPI_LKEY_CockpitLeanRight`.
    LeanRight,
    /// Back into the seat. C++: `OAPI_LKEY_CockpitDontLean`.
    LeanBack,
    /// Closer to the target. C++: `OAPI_LKEY_TrackAdvance`.
    Advance,
    /// Away from it. C++: `OAPI_LKEY_TrackRetreat`.
    Retreat,
    /// Into the cockpit, or out of it. C++: `OAPI_LKEY_ToggleCamInternal`.
    Cockpit,
    /// Moves the view to the left over the instrument panel.
    /// C++: `OAPI_LKEY_PanelShiftLeft`.
    ShiftLeft,
    /// C++: `OAPI_LKEY_PanelShiftRight`.
    ShiftRight,
    /// C++: `OAPI_LKEY_PanelShiftUp`.
    ShiftUp,
    /// C++: `OAPI_LKEY_PanelShiftDown`.
    ShiftDown,
    /// To the panel beside this one. C++: `OAPI_LKEY_PanelSwitchLeft`.
    PanelToLeft,
    /// C++: `OAPI_LKEY_PanelSwitchRight`.
    PanelToRight,
    /// C++: `OAPI_LKEY_PanelSwitchUp`.
    PanelAbove,
    /// C++: `OAPI_LKEY_PanelSwitchDown`.
    PanelBelow,
    /// Glass around the pilot, a panel or a room. C++: `OAPI_LKEY_TogglePanelMode`.
    NextInterior,
    /// The head-up display on or off. C++: `OAPI_LKEY_HUD`.
    HeadUp,
    /// Its next mode. C++: `OAPI_LKEY_HUDMode`.
    NextHeadUpMode,
    /// Its next color. C++: `OAPI_LKEY_HUDColour`.
    NextHeadUpColor,
    /// What it shows the way to. C++: `OAPI_LKEY_HUDReference`.
    HeadUpReference,
    /// The ship to which it shows the way, by its name. C++: `OAPI_LKEY_HUDTarget`.
    HeadUpTarget,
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
    /// Names of places on the ground. C++: `OAPI_LKEY_ToggleSurfaceLabels`.
    Places,
    /// Begins to record, or ends the recording or the film.
    /// C++: `OAPI_LKEY_ToggleRecPlay`.
    Record,
    /// Saves the flight. C++: `OAPI_LKEY_Quicksave`.
    Quicksave,
    /// Ends the flight. C++: `OAPI_LKEY_Quit`.
    Quit,
}
// ANCHOR_END: action

// ANCHOR: chord
/// A key, together with the keys that have to be held with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chord {
    /// The key, by its place on the keyboard.
    pub key: KeyCode,
    /// Whether `Shift` belongs to it.
    pub shift: bool,
    /// Whether `Ctrl` belongs to it.
    pub ctrl: bool,
    /// Whether `Alt` belongs to it.
    pub alt: bool,
}

impl Chord {
    /// Whether exactly the right modifiers are held.
    fn fits(self, keys: &ButtonInput<KeyCode>) -> bool {
        use KeyCode::*;
        self.shift == keys.any_pressed([ShiftLeft, ShiftRight])
            && self.ctrl == keys.any_pressed([ControlLeft, ControlRight])
            && self.alt == keys.any_pressed([AltLeft, AltRight])
    }
}
// ANCHOR_END: chord

// ANCHOR: names
/// The names of the keys in `keymap.cfg`. C++: `keyname`.
const NAMES: [(&str, KeyCode); 95] = [
    ("ESC", KeyCode::Escape),
    ("1", KeyCode::Digit1),
    ("2", KeyCode::Digit2),
    ("3", KeyCode::Digit3),
    ("4", KeyCode::Digit4),
    ("5", KeyCode::Digit5),
    ("6", KeyCode::Digit6),
    ("7", KeyCode::Digit7),
    ("8", KeyCode::Digit8),
    ("9", KeyCode::Digit9),
    ("0", KeyCode::Digit0),
    ("MINUS", KeyCode::Minus),
    ("EQUALS", KeyCode::Equal),
    ("BACK", KeyCode::Backspace),
    ("TAB", KeyCode::Tab),
    ("Q", KeyCode::KeyQ),
    ("W", KeyCode::KeyW),
    ("E", KeyCode::KeyE),
    ("R", KeyCode::KeyR),
    ("T", KeyCode::KeyT),
    ("Y", KeyCode::KeyY),
    ("U", KeyCode::KeyU),
    ("I", KeyCode::KeyI),
    ("O", KeyCode::KeyO),
    ("P", KeyCode::KeyP),
    ("LBRACKET", KeyCode::BracketLeft),
    ("RBRACKET", KeyCode::BracketRight),
    ("RETURN", KeyCode::Enter),
    ("A", KeyCode::KeyA),
    ("S", KeyCode::KeyS),
    ("D", KeyCode::KeyD),
    ("F", KeyCode::KeyF),
    ("G", KeyCode::KeyG),
    ("H", KeyCode::KeyH),
    ("J", KeyCode::KeyJ),
    ("K", KeyCode::KeyK),
    ("L", KeyCode::KeyL),
    ("SEMICOLON", KeyCode::Semicolon),
    ("APOSTROPHE", KeyCode::Quote),
    ("GRAVE", KeyCode::Backquote),
    ("BACKSLASH", KeyCode::Backslash),
    ("Z", KeyCode::KeyZ),
    ("X", KeyCode::KeyX),
    ("C", KeyCode::KeyC),
    ("V", KeyCode::KeyV),
    ("B", KeyCode::KeyB),
    ("N", KeyCode::KeyN),
    ("M", KeyCode::KeyM),
    ("COMMA", KeyCode::Comma),
    ("PERIOD", KeyCode::Period),
    ("SLASH", KeyCode::Slash),
    ("MULTIPLY", KeyCode::NumpadMultiply),
    ("SPACE", KeyCode::Space),
    ("CAPITAL", KeyCode::CapsLock),
    ("F1", KeyCode::F1),
    ("F2", KeyCode::F2),
    ("F3", KeyCode::F3),
    ("F4", KeyCode::F4),
    ("F5", KeyCode::F5),
    ("F6", KeyCode::F6),
    ("F7", KeyCode::F7),
    ("F8", KeyCode::F8),
    ("F9", KeyCode::F9),
    ("F10", KeyCode::F10),
    ("NUMLOCK", KeyCode::NumLock),
    ("SCROLL", KeyCode::ScrollLock),
    ("NUMPAD7", KeyCode::Numpad7),
    ("NUMPAD8", KeyCode::Numpad8),
    ("NUMPAD9", KeyCode::Numpad9),
    ("SUBTRACT", KeyCode::NumpadSubtract),
    ("NUMPAD4", KeyCode::Numpad4),
    ("NUMPAD5", KeyCode::Numpad5),
    ("NUMPAD6", KeyCode::Numpad6),
    ("ADD", KeyCode::NumpadAdd),
    ("NUMPAD1", KeyCode::Numpad1),
    ("NUMPAD2", KeyCode::Numpad2),
    ("NUMPAD3", KeyCode::Numpad3),
    ("NUMPAD0", KeyCode::Numpad0),
    ("DECIMAL", KeyCode::NumpadDecimal),
    ("OEM_102", KeyCode::IntlBackslash),
    ("F11", KeyCode::F11),
    ("F12", KeyCode::F12),
    ("NUMPADENTER", KeyCode::NumpadEnter),
    ("DIVIDE", KeyCode::NumpadDivide),
    ("SYSRQ", KeyCode::PrintScreen),
    ("HOME", KeyCode::Home),
    ("UP", KeyCode::ArrowUp),
    ("PGUP", KeyCode::PageUp),
    ("LEFT", KeyCode::ArrowLeft),
    ("RIGHT", KeyCode::ArrowRight),
    ("END", KeyCode::End),
    ("DOWN", KeyCode::ArrowDown),
    ("PGDOWN", KeyCode::PageDown),
    ("INSERT", KeyCode::Insert),
    ("DELETE", KeyCode::Delete),
];

/// The key with this name.
pub fn key_named(name: &str) -> Option<KeyCode> {
    let mut names = NAMES.iter();
    let (_, key) = names.find(|(other, _)| other.eq_ignore_ascii_case(name))?;
    Some(*key)
}

/// The name of a key, if it has one.
pub fn name_of(key: KeyCode) -> Option<&'static str> {
    let (name, _) = NAMES.iter().find(|(_, other)| *other == key)?;
    Some(name)
}

/// The letter, the digit or the sign on a key.
pub fn letter(key: KeyCode) -> Option<char> {
    match name_of(key)? {
        "MINUS" => Some('-'),
        "EQUALS" => Some('='),
        "COMMA" => Some(','),
        "PERIOD" => Some('.'),
        "SEMICOLON" => Some(';'),
        "APOSTROPHE" => Some('\''),
        "SLASH" => Some('/'),
        name => name.chars().next().filter(|_| name.len() == 1),
    }
}

// ANCHOR: read_chord
/// Reads a key such as `NUMPAD2 CTRL`. C++: `Keymap::ScanStr`.
// DIVERGES: the original can ask for one of two modifiers, as in `LCTRL`. Here both do.
fn chord(text: &str) -> Option<Chord> {
    let mut words = text.split_whitespace();
    let mut chord = Chord {
        key: key_named(words.next()?)?,
        shift: false,
        ctrl: false,
        alt: false,
    };
    for word in words {
        match word.to_ascii_uppercase().as_str() {
            "SHIFT" | "LSHIFT" | "RSHIFT" => chord.shift = true,
            "CTRL" | "LCTRL" | "RCTRL" => chord.ctrl = true,
            "ALT" | "LALT" | "RALT" => chord.alt = true,
            _ => {}
        }
    }
    Some(chord)
}
// ANCHOR_END: read_chord

/// C++: `Keymap::PrintStr`.
impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(name_of(self.key).unwrap_or_default())?;
        let modifiers = [
            (self.shift, "SHIFT"),
            (self.ctrl, "CTRL"),
            (self.alt, "ALT"),
        ];
        let mut held = modifiers.iter().filter(|(held, _)| *held);
        held.try_for_each(|(_, name)| write!(f, " {name}"))
    }
}
// ANCHOR_END: names

// ANCHOR: keymap
/// An action, its name in the file `keymap.cfg`, and its key, if it has one.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Binding {
    name: &'static str,
    action: Action,
    chord: Option<Chord>,
}

/// Which key does what.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct Keymap(Vec<Binding>);

/// The keys of the original. C++: `lkeyspec`.
impl Default for Keymap {
    fn default() -> Self {
        use Action::*;
        use Control::{Brake, Cut, Fire, Lower, Raise};
        use Group::{
            Back, BankLeft, BankRight, Down, Forward, Left, Main, PitchDown, PitchUp,
            Retro, Right, Up, YawLeft, YawRight,
        };
        let program = |program| Ship(Order::Autopilot(program));
        let toward = |direction| program(Program::Toward(direction));
        let turn = |device| Ship(Order::Operate(device, Turn::Other));
        let brake = |turn| Ship(Order::Operate(Device::AirBrake, turn));
        let bindings = [
            ("CockpitCamRotateLeft", LookLeft, "LEFT ALT"),
            ("CockpitCamRotateRight", LookRight, "RIGHT ALT"),
            ("CockpitCamRotateUp", LookUp, "UP ALT"),
            ("CockpitCamRotateDown", LookDown, "DOWN ALT"),
            ("CockpitCamDontLean", LeanBack, "DOWN CTRL ALT"),
            ("CockpitCamLeanForward", LeanForward, "UP CTRL ALT"),
            ("CockpitCamLeanLeft", LeanLeft, "LEFT CTRL ALT"),
            ("CockpitCamLeanRight", LeanRight, "RIGHT CTRL ALT"),
            ("CockpitResetCam", LookAhead, "HOME"),
            ("TrackCamRotateLeft", RotateLeft, "LEFT CTRL"),
            ("TrackCamRotateRight", RotateRight, "RIGHT CTRL"),
            ("TrackCamRotateUp", RotateUp, "UP CTRL"),
            ("TrackCamRotateDown", RotateDown, "DOWN CTRL"),
            ("TrackCamAdvance", Advance, "PGDOWN"),
            ("TrackCamRetreat", Retreat, "PGUP"),
            ("GroundCamTiltLeft", TiltLeft, "LEFT"),
            ("GroundCamTiltRight", TiltRight, "RIGHT"),
            ("GroundCamTiltUp", TiltUp, "UP"),
            ("GroundCamTiltDown", TiltDown, "DOWN"),
            ("PanelShiftLeft", Action::ShiftLeft, "LEFT"),
            ("PanelShiftRight", Action::ShiftRight, "RIGHT"),
            ("PanelShiftUp", ShiftUp, "UP"),
            ("PanelShiftDown", ShiftDown, "DOWN"),
            ("PanelSwitchLeft", PanelToLeft, "LEFT CTRL"),
            ("PanelSwitchRight", PanelToRight, "RIGHT CTRL"),
            ("PanelSwitchUp", PanelAbove, "UP CTRL"),
            ("PanelSwitchDown", PanelBelow, "DOWN CTRL"),
            ("TogglePanelMode", NextInterior, "F8"),
            ("IncMainThrust", Hold(Raise(Lever::Main)), "ADD CTRL"),
            ("DecMainThrust", Hold(Lower(Lever::Main)), "SUBTRACT CTRL"),
            ("KillMainRetroThrust", Hold(Cut), "MULTIPLY"),
            ("OverrideFullMainThrust", Hold(Fire(Main)), "ADD"),
            ("OverrideFullRetroThrust", Hold(Fire(Retro)), "SUBTRACT"),
            ("IncHoverThrust", Hold(Raise(Lever::Hover)), "NUMPAD0"),
            ("DecHoverThrust", Hold(Lower(Lever::Hover)), "DECIMAL"),
            ("RCSEnable", Ship(Order::SwitchThrusters), "DIVIDE CTRL"),
            ("RCSMode", Ship(Order::ChangeThrusterMode), "DIVIDE"),
            ("RCSPitchUp", Hold(Fire(PitchUp)), "NUMPAD2"),
            ("RCSPitchDown", Hold(Fire(PitchDown)), "NUMPAD8"),
            ("RCSYawLeft", Hold(Fire(YawLeft)), "NUMPAD1"),
            ("RCSYawRight", Hold(Fire(YawRight)), "NUMPAD3"),
            ("RCSBankLeft", Hold(Fire(BankLeft)), "NUMPAD4"),
            ("RCSBankRight", Hold(Fire(BankRight)), "NUMPAD6"),
            ("RCSUp", Hold(Fire(Up)), "NUMPAD2"),
            ("RCSDown", Hold(Fire(Down)), "NUMPAD8"),
            ("RCSLeft", Hold(Fire(Left)), "NUMPAD1"),
            ("RCSRight", Hold(Fire(Right)), "NUMPAD3"),
            ("RCSForward", Hold(Fire(Forward)), "NUMPAD6"),
            ("RCSBack", Hold(Fire(Back)), "NUMPAD9"),
            ("LPRCSPitchUp", HoldGently(Fire(PitchUp)), "NUMPAD2 CTRL"),
            (
                "LPRCSPitchDown",
                HoldGently(Fire(PitchDown)),
                "NUMPAD8 CTRL",
            ),
            ("LPRCSYawLeft", HoldGently(Fire(YawLeft)), "NUMPAD1 CTRL"),
            ("LPRCSYawRight", HoldGently(Fire(YawRight)), "NUMPAD3 CTRL"),
            ("LPRCSBankLeft", HoldGently(Fire(BankLeft)), "NUMPAD4 CTRL"),
            (
                "LPRCSBankRight",
                HoldGently(Fire(BankRight)),
                "NUMPAD6 CTRL",
            ),
            ("LPRCSUp", HoldGently(Fire(Up)), "NUMPAD2 CTRL"),
            ("LPRCSDown", HoldGently(Fire(Down)), "NUMPAD8 CTRL"),
            ("LPRCSLeft", HoldGently(Fire(Left)), "NUMPAD1 CTRL"),
            ("LPRCSRight", HoldGently(Fire(Right)), "NUMPAD3 CTRL"),
            ("LPRCSForward", HoldGently(Fire(Forward)), "NUMPAD6 CTRL"),
            ("LPRCSBack", HoldGently(Fire(Back)), "NUMPAD9 CTRL"),
            ("NMHoldAltitude", program(Program::HoldAltitude), "A"),
            ("NMHLevel", program(Program::HoldLevel), "L"),
            ("NMPrograde", toward(Direction::Prograde), "LBRACKET"),
            ("NMRetrograde", toward(Direction::Retrograde), "RBRACKET"),
            ("NMNormal", toward(Direction::Normal), "SEMICOLON"),
            ("NMAntinormal", toward(Direction::Antinormal), "APOSTROPHE"),
            ("NMKillrot", program(Program::KillRotation), "NUMPAD5"),
            ("IncElevatorTrim", Hold(Raise(Lever::Trim)), "DELETE"),
            ("DecElevatorTrim", Hold(Lower(Lever::Trim)), "INSERT"),
            ("WheelbrakeLeft", Hold(Brake(Wheel::Left)), "COMMA"),
            ("WheelbrakeRight", Hold(Brake(Wheel::Right)), "PERIOD"),
            // New: in the original these keys are fixed, most of them in the module of
            // the Delta-glider, and have no names.
            ("ControlSurfaces", Ship(Order::SwitchRudders), "DIVIDE ALT"),
            ("Gear", turn(Device::Gear), "G"),
            ("NoseCone", turn(Device::NoseCone), "K"),
            ("AirBrakeOpen", brake(Turn::Open), "B"),
            ("AirBrakeClose", brake(Turn::Close), "B CTRL"),
            ("OuterAirlock", turn(Device::OuterLock), "O"),
            ("InnerAirlock", turn(Device::InnerLock), "O CTRL"),
            ("TopHatch", turn(Device::Hatch), "U"),
            ("Radiator", turn(Device::Radiator), "D"),
            ("IncScramThrust", Hold(Raise(Lever::Ramjet)), "ADD ALT"),
            ("DecScramThrust", Hold(Lower(Lever::Ramjet)), "SUBTRACT ALT"),
            ("IncPodThrust", Hold(Raise(Lever::Pods)), "NUMPAD0 CTRL"),
            ("DecPodThrust", Hold(Lower(Lever::Pods)), "DECIMAL CTRL"),
            // New: in the original these are only switches on the panel.
            ("RetroDoors", turn(Device::RetroDoors), "K CTRL"),
            ("Ladder", turn(Device::Ladder), "K ALT"),
            ("PodsAhead", Hold(Raise(Lever::Tilt(None))), "NUMPAD0 ALT"),
            ("PodsBack", Hold(Lower(Lever::Tilt(None))), "DECIMAL ALT"),
            ("CargoDoors", turn(Device::CargoDoors), "K"),
            ("Antenna", turn(Device::Antenna), "U CTRL"),
            ("Speedbrake", turn(Device::Speedbrake), "B CTRL"),
            ("Device1", turn(Device::Own(1)), "1 CTRL"),
            ("Device2", turn(Device::Own(2)), "2 CTRL"),
            ("Device3", turn(Device::Own(3)), "3 CTRL"),
            ("Device4", turn(Device::Own(4)), "4 CTRL"),
            ("Device5", turn(Device::Own(5)), "5 CTRL"),
            ("Device6", turn(Device::Own(6)), "6 CTRL"),
            ("Device7", turn(Device::Own(7)), "7 CTRL"),
            ("Device8", turn(Device::Own(8)), "8 CTRL"),
            ("Device9", turn(Device::Own(9)), "9 CTRL"),
            ("Jettison", Ship(Order::Jettison), "J"),
            ("Grapple", Ship(Order::Grapple), "8"),
            ("FoldArm", Ship(Order::FoldArm), "9"),
            ("Walk", Ship(Order::Walk), "E"),
            ("ArmClamps", Ship(Order::Arm), "C ALT"),
            ("Clamp1", Ship(Order::Clamp(0)), "1 ALT"),
            ("Clamp2", Ship(Order::Clamp(1)), "2 ALT"),
            ("Clamp3", Ship(Order::Clamp(2)), "3 ALT"),
            ("Clamp4", Ship(Order::Clamp(3)), "4 ALT"),
            ("Clamp5", Ship(Order::Clamp(4)), "5 ALT"),
            ("Clamp6", Ship(Order::Clamp(5)), "6 ALT"),
            ("Beacons", Ship(Order::Beacons), "L CTRL"),
            ("SearchLight", Ship(Order::SearchLight), "L ALT"),
            ("HUD", HeadUp, "H CTRL"),
            ("HUDMode", NextHeadUpMode, "H"),
            ("HUDColour", NextHeadUpColor, "H ALT"),
            ("HUDReference", HeadUpReference, "R CTRL"),
            ("HUDTarget", HeadUpTarget, "R CTRL ALT"),
            ("Undock", Ship(Order::Undock), "D CTRL"),
            ("IncSimSpeed", Faster, "T"),
            ("DecSimSpeed", Slower, "R"),
            ("IncFOV", WidenView, "X"),
            ("DecFOV", NarrowView, "Z"),
            ("StepIncFOV", WidenViewByStep, "X CTRL"),
            ("StepDecFOV", NarrowViewByStep, "Z CTRL"),
            ("ToggleCamInternal", Cockpit, "F1"),
            ("ToggleTrackMode", NextTrackMode, "F2"),
            ("TogglePlanetarium", Planetarium, "F9"),
            ("ToggleSurfaceLabels", Places, "F9 ALT"),
            ("Pause", Action::Pause, "P CTRL"),
            ("Quicksave", Quicksave, "S CTRL"),
            ("Quit", Quit, "Q CTRL"),
            ("MainMenu", Menu, "F4"),
            ("DlgHelp", Open(Tool::Keys), "F1 ALT"),
            ("DlgCamera", Open(Tool::Camera), "F1 CTRL"),
            ("DlgSimspeed", Open(Tool::Time), "F2 CTRL"),
            ("DlgCustomCmd", Open(Tool::Functions), "F4 CTRL"),
            ("DlgVisualHelpers", Open(Tool::Helpers), "F9 CTRL"),
            ("DlgRecorder", Open(Tool::Recorder), "F5 CTRL"),
            ("ToggleRecPlay", Record, "C CTRL"),
            ("DlgCapture", Open(Tool::Pictures), "SYSRQ CTRL"),
            ("DlgInfo", Open(Tool::Facts), "I CTRL"),
            ("DlgMap", Open(Tool::Map), "M CTRL"),
            ("DlgOptions", Open(Tool::Settings), "F6"),
            // New: a fixed key in the modules of the ships.
            ("ShipControls", Open(Tool::Controls), "SPACE CTRL"),
            ("DlgSelectVessel", Open(Tool::Ships), "F3"),
            ("SelectPrevVessel", PreviousShip, "F3 CTRL"),
        ];
        let bindings = bindings.into_iter().map(|(name, action, key)| Binding {
            name,
            action,
            chord: chord(key),
        });
        Self(bindings.collect())
    }
}

impl Binding {
    /// Whether the key is held, with the right modifiers.
    fn is_held(&self, keys: &ButtonInput<KeyCode>) -> bool {
        self.chord
            .is_some_and(|chord| keys.pressed(chord.key) && chord.fits(keys))
    }
}

impl Keymap {
    /// Takes over what a file says. An action that it does not name keeps its key, and an
    /// action with a key that does not exist has none. C++: `Keymap::Read`.
    pub fn read(&mut self, text: &str) {
        let config = Config::parse(text);
        for binding in &mut self.0 {
            if let Some(entry) = config.get(binding.name) {
                binding.chord = chord(entry.value);
            }
        }
    }

    // ANCHOR: lines
    /// All actions, with their names in the file and their keys.
    pub fn lines(&self) -> impl Iterator<Item = (&'static str, Option<Chord>)> {
        self.0.iter().map(|binding| (binding.name, binding.chord))
    }

    /// The key of the action with this name.
    pub fn key(&self, action: Action) -> Option<Chord> {
        self.chords(action).next()
    }
    // ANCHOR_END: lines

    fn chords(&self, action: Action) -> impl Iterator<Item = Chord> {
        let bindings = self.0.iter().filter(move |other| other.action == action);
        bindings.filter_map(|binding| binding.chord)
    }

    // ANCHOR: holds
    /// Whether a key for this action is held down.
    fn holds(&self, keys: &ButtonInput<KeyCode>, action: Action) -> bool {
        self.chords(action)
            .any(|chord| keys.pressed(chord.key) && chord.fits(keys))
    }
    // ANCHOR_END: holds

    /// Whether a key for this action has just been pressed.
    fn presses(&self, keys: &ButtonInput<KeyCode>, action: Action) -> bool {
        self.chords(action)
            .any(|chord| keys.just_pressed(chord.key) && chord.fits(keys))
    }

    /// Everything whose key has just been pressed.
    fn pressed(&self, keys: &ButtonInput<KeyCode>) -> impl Iterator<Item = Action> {
        self.0.iter().filter_map(|binding| {
            let chord = binding.chord?;
            let is_pressed = keys.just_pressed(chord.key) && chord.fits(keys);
            is_pressed.then_some(binding.action)
        })
    }

    // ANCHOR: balance
    /// -1, 0 or 1 for a pair of opposite actions.
    fn balance(&self, keys: &ButtonInput<KeyCode>, [minus, plus]: [Action; 2]) -> f64 {
        let held = |action| f64::from(u8::from(self.holds(keys, action)));
        held(plus) - held(minus)
    }
    // ANCHOR_END: balance

    // ANCHOR: hands
    /// What the hands of a pilot do at the moment, with the strength of each hand.
    fn hands(
        &self,
        keys: &ButtonInput<KeyCode>,
    ) -> impl Iterator<Item = (Control, f64)> {
        let held = self.0.iter().filter(|binding| binding.is_held(keys));
        held.filter_map(|binding| match binding.action {
            Action::Hold(control) => Some((control, 1.0)),
            Action::HoldGently(control) => Some((control, 0.1)),
            _ => None,
        })
    }
    // ANCHOR_END: hands
}

/// The lines of the file `keymap.cfg`. C++: `Keymap::Write`.
impl fmt::Display for Keymap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|Binding { name, chord, .. }| {
            match chord {
                Some(chord) => writeln!(f, "{name} = {chord}"),
                // There is no key with this name, neither here nor in the original.
                None => writeln!(f, "{name} = NONE"),
            }
        })
    }
}

/// The small cross on a joystick: to the right and up, from -1 to 1. It turns the
/// camera, as the arrow keys do.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Hat(pub [f64; 2]);

/// The keys and what they mean, for systems that ask for actions.
#[derive(SystemParam)]
pub struct Controls<'w> {
    keymap: Res<'w, Keymap>,
    keys: Res<'w, Keyboard>,
}

impl Controls<'_> {
    /// Whether this has just been asked for.
    pub fn asks_for(&self, action: Action) -> bool {
        self.keymap.presses(&self.keys.0, action)
    }

    /// -1, 0 or 1 for a pair of opposite actions, as long as their keys are held.
    pub fn balance(&self, pair: [Action; 2]) -> f64 {
        self.keymap.balance(&self.keys.0, pair)
    }

    /// What has just been asked of the ship.
    pub fn orders(&self) -> impl Iterator<Item = Order> {
        let pressed = self.keymap.pressed(&self.keys.0);
        pressed.filter_map(|action| match action {
            Action::Ship(order) => Some(order),
            _ => None,
        })
    }

    /// The windows that somebody has just asked for.
    pub fn tools(&self) -> impl Iterator<Item = Tool> {
        let pressed = self.keymap.pressed(&self.keys.0);
        pressed.filter_map(|action| match action {
            Action::Open(tool) => Some(tool),
            _ => None,
        })
    }

    /// What the hands of a pilot do at the moment.
    pub fn hands(&self) -> impl Iterator<Item = (Control, f64)> {
        self.keymap.hands(&self.keys.0)
    }
}
// ANCHOR_END: keymap

#[cfg(test)]
mod tests {
    use orbiter_core::ships::atlantis::orbiter;
    use orbiter_core::ships::glider::delta_glider;
    use orbiter_core::ships::shuttle_a::shuttle_a;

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

    // ANCHOR: test_keys
    #[test]
    fn no_ship_does_two_things_with_one_key() {
        /// Whether some ship has both things.
        fn are_together(one: Action, two: Action) -> bool {
            let [
                Action::Ship(Order::Operate(one, _)),
                Action::Ship(Order::Operate(two, _)),
            ] = [one, two]
            else {
                return true;
            };
            let ships = [delta_glider(true), shuttle_a(), orbiter()];
            ships.iter().any(|ship| {
                let has = |device| ship.switches.iter().any(|s| s.device == device);
                has(one) && has(two)
            })
        }
        /// Whether an action turns the ship (true) or moves it (false).
        fn turns(action: Action) -> Option<bool> {
            let (Action::Hold(control) | Action::HoldGently(control)) = action else {
                return None;
            };
            match control {
                Control::Fire(group) if group.turns() => Some(true),
                Control::Fire(group) if group.moves() => Some(false),
                _ => None,
            }
        }
        /// The arrows move a camera outside, or a panel inside. Both are never there.
        fn is_elsewhere(action: Action) -> bool {
            use Action::*;
            let around = [RotateLeft, RotateRight, RotateUp, RotateDown];
            let tilt = [TiltLeft, TiltRight, TiltUp, TiltDown];
            around.contains(&action) || tilt.contains(&action)
        }
        let Keymap(bindings) = Keymap::default();
        assert!(bindings.iter().all(|binding| binding.chord.is_some()));
        for (index, one) in bindings.iter().enumerate() {
            for two in bindings[..index]
                .iter()
                .filter(|two| two.chord == one.chord && !is_elsewhere(two.action))
            {
                let modes = [one, two].map(|binding| turns(binding.action));
                let differ = matches!(modes, [Some(a), Some(b)] if a != b);
                let clash = !differ && are_together(one.action, two.action);
                assert!(!clash, "{} and {}", one.name, two.name);
            }
        }
    }
    // ANCHOR_END: test_keys

    #[test]
    fn a_pilot_brings_a_keymap_along() {
        let mut keymap = Keymap::default();
        keymap
            .read("RCSPitchUp = K LCTRL ALT\nPause = HAMMER\nWheelbrakeLeft = COMMA\n");
        let text = keymap.to_string();
        assert!(text.contains("RCSPitchUp = K CTRL ALT\n"), "{text}");
        assert!(text.contains("Pause = NONE\n"));
        assert!(text.contains("RCSPitchDown = NUMPAD8\n"));
        let mut again = Keymap::default();
        again.read(&text);
        assert!(again == keymap, "{again}");
    }

    #[test]
    fn hands_have_a_strength() {
        let keymap = Keymap::default();
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::Numpad2);
        let hands = |keys: &_| keymap.hands(keys).collect::<Vec<_>>();
        let nose = Control::Fire(Group::PitchUp);
        let up = Control::Fire(Group::Up);
        assert_eq!(hands(&keys), [(nose, 1.0), (up, 1.0)]);
        keys.press(KeyCode::ControlLeft);
        assert_eq!(hands(&keys), [(nose, 0.1), (up, 0.1)]);
    }
}
