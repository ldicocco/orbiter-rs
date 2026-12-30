//! What a script wants from the program around the simulation, and what this program tells
//! it: about the camera, the keyboard, and the person who sits there.
//!
//! New: the original's interpreter calls the program itself. This crate knows no window, so
//! it writes down what it wants.

use std::collections::BTreeSet;
use std::mem;

use bevy::prelude::*;
use orbiter_core::camera::Preset;
use orbiter_core::glam::DVec3;

use crate::tables::constants;

// ANCHOR: request
/// Something that only the program with the window can do.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    /// Looks at something from somewhere. C++: `oapiSetCameraMode`.
    View(Box<Preset>),
    /// Looks at another thing. C++: `oapiCameraAttach`.
    LookAt {
        /// A ship, a body or a base.
        target: Entity,
        /// From its cockpit, from outside, or as it is now.
        from_outside: Option<bool>,
    },
    /// Changes the opening angle of the camera, in radians from the middle to the upper
    /// edge. C++: `oapiCameraSetAperture`.
    Aperture(f64),
    /// Presses a key, together with others. The numbers are those of DirectInput.
    /// C++: `oapiSimulateBufferedKey`.
    Key {
        /// The key.
        key: u32,
        /// The keys that are held meanwhile.
        with: Vec<u32>,
    },
    /// Stops the time, or lets it go on. C++: `oapiSetPause`.
    Pause(bool),
    /// Shows a short message. C++: `oapiAddNotification`.
    Notice(String),
    /// Saves the flight under this name. C++: `oapiSaveScenario`.
    Save(String),
}

/// What scripts want at the moment. The program takes it away once in a frame.
#[derive(Resource, Clone, Debug, Default)]
pub struct Requests(Vec<Request>);

impl Requests {
    /// Writes a wish down.
    pub(crate) fn add(&mut self, request: Request) {
        self.0.push(request);
    }

    /// Takes all of them away, in their order.
    pub fn take(&mut self) -> Vec<Request> {
        mem::take(&mut self.0)
    }
}
// ANCHOR_END: request

// ANCHOR: question
/// A question to the person at the keyboard. C++: `oapiOpenInputBoxEx`.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Question {
    /// What the script wants to know, or `None` if nobody asks.
    pub title: Option<String>,
    /// The answer to the last question.
    pub answer: Option<String>,
}

impl Question {
    /// Answers it.
    pub fn reply(&mut self, answer: String) {
        self.title = None;
        self.answer = Some(answer);
    }
}
// ANCHOR_END: question

/// The cockpit that the pilot sees, or has seen before a look from outside.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Interior {
    /// Only glass. C++: `COCKPIT_GENERIC`.
    #[default]
    Glass,
    /// An instrument panel. C++: `COCKPIT_PANELS`.
    Panel,
    /// A room. C++: `COCKPIT_VIRTUAL`.
    Room,
}

/// What the program knows and the simulation does not: where the camera is, and how large
/// its picture.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Lens {
    /// What it looks at.
    pub target: Option<Entity>,
    /// Where it is, in the global frame.
    pub position: DVec3,
    /// Where it looks, in the global frame.
    pub direction: DVec3,
    /// Its opening angle, as in [`Request::Aperture`].
    pub aperture: f64,
    /// Whether it is in the cockpit.
    pub is_inside: bool,
    /// The kind of the cockpit.
    pub interior: Interior,
    /// The width and the height of the picture, in pixels.
    pub size: [u32; 2],
}

/// The keys that are held at the moment, as numbers of DirectInput.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Keyboard {
    /// Those that are down.
    pub held: BTreeSet<u32>,
    /// Those that have just gone down.
    pub pressed: Vec<u32>,
    /// Those that somebody has just let go.
    pub released: Vec<u32>,
}

impl Keyboard {
    /// All keys, with their names and numbers. Some have two names.
    pub fn keys() -> impl Iterator<Item = (&'static str, u32)> {
        let numbers = constants("OAPI_KEY");
        numbers.filter_map(|(name, number)| Some((name, number.try_into().ok()?)))
    }

    /// The number of the key with this name, such as `LCONTROL`. C++: `OAPI_KEY_LCONTROL`.
    pub fn key(name: &str) -> Option<u32> {
        let (_, number) = Self::keys().find(|(key, _)| *key == name)?;
        Some(number)
    }
}

/// The line for debugging at the lower edge of the window. C++: `oapiDebugString`.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct DebugLine(pub String);

// ANCHOR: elapsed
/// The real time since the beginning of the flight, in seconds: the sum of all frames. In a
/// program without frames it is what this program says. C++: `TimeData::SysT0`.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Elapsed {
    /// The sum.
    pub sum: f64,
    /// The last frame.
    pub step: f64,
}
// ANCHOR_END: elapsed
