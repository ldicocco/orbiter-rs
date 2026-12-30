//! Pictures of what the camera sees: one, or many that become a video, with its sound.
//!
//! Port of: Src/Orbiter/Orbiter.cpp, Src/Orbiter/DlgCapture.cpp
//! Not ported: pictures for the clipboard; other formats than PNG

use std::path::PathBuf;
use std::{fs, io};

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use orbiter_sim::playback::Film;
use orbiter_sim::session::FlightResources;
use orbiter_view::sound::Loudspeaker;

use crate::choices::Choices;
use crate::control::{Paused, tell};
use crate::stage::{Current, Flights};

// ANCHOR: camera
/// What somebody wants to have.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Wanted {
    /// Whether the boxes with texts, the buttons and the windows are not on the picture.
    pub(crate) hides: bool,
    /// So many pictures for every second, until somebody stops them. Without a number it is
    /// only one. C++: `CFG_CAPTUREPRM::SequenceSkip`.
    pub(crate) rate: Option<f64>,
}

/// The pictures that are made at the moment.
#[derive(Resource, Clone, Debug, Default)]
pub(crate) enum Shoot {
    #[default]
    Nothing,
    /// One picture, with this name.
    One { path: PathBuf, hides: bool },
    /// It was taken in the last frame.
    Taken(PathBuf),
    /// Many of them in a folder.
    Many {
        folder: PathBuf,
        hides: bool,
        rate: f64,
        count: u32,
        /// Whether they end with the film.
        has_film: bool,
    },
}

impl Shoot {
    /// How many pictures of a sequence are there.
    pub(crate) fn count(&self) -> Option<u32> {
        match self {
            Self::Many { count, .. } => Some(*count),
            _ => None,
        }
    }

    /// The time between two pictures of a sequence, in seconds. The world goes on by
    /// exactly this time, however long the computer needs for a picture.
    // DIVERGES: in the original it goes on by the time that really has passed. A video
    // made of such pictures runs too slowly and not evenly.
    pub(crate) fn step(&self) -> Option<f64> {
        match self {
            Self::Many { rate, .. } => Some(rate.recip()),
            _ => None,
        }
    }
}

/// Whether the boxes, the buttons and the windows are hidden at the moment.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Curtain(pub(crate) bool);
// ANCHOR_END: camera

// ANCHOR: begin
/// The folder for pictures, beside the saved flights.
pub(crate) fn folder(world: &World) -> Option<PathBuf> {
    let places = world.get_resource::<Flights>()?.0.as_ref()?;
    Some(places.flights().join("Pictures"))
}

/// Prepares one picture, or begins a sequence. C++: `Orbiter::StartCaptureFrames`.
pub(crate) fn begin(world: &mut World, wanted: Wanted) {
    let name = world.get_resource::<Current>();
    let name = name.map(|current| current.kind().to_owned());
    let (Some(folder), Some(name)) = (folder(world), name) else {
        return;
    };
    let Wanted { hides, rate } = wanted;
    let has_film = world.contains_resource::<Film>();
    let has_sound = world.resource::<Choices>().now.sound.enabled;
    let mut shoot = || -> io::Result<Shoot> {
        let free = |end: &str| {
            let mut paths = (1..).map(|n| folder.join(format!("{name} {n:04}{end}")));
            paths.find(|path| !path.exists()).unwrap_or_default()
        };
        fs::create_dir_all(&folder)?;
        let Some(rate) = rate else {
            let path = free(".png");
            return Ok(Shoot::One { path, hides });
        };
        let folder = free("");
        fs::create_dir(&folder)?;
        if has_sound && let Some(mut speaker) = world.get_resource_mut::<Loudspeaker>()
        {
            speaker.record(&folder.join("sound.wav"))?;
        }
        Ok(Shoot::Many {
            folder,
            hides,
            rate,
            count: 0,
            has_film,
        })
    };
    match shoot() {
        Ok(shoot) => {
            world.insert_resource(shoot);
        }
        Err(error) => tell(world, format!("Not possible: {error}")),
    }
}

/// Ends a sequence. C++: `Orbiter::StopCaptureFrames`.
pub(crate) fn stop(world: &mut World) {
    let shoot = std::mem::take(&mut *world.resource_mut::<Shoot>());
    if let Shoot::Many { folder, count, .. } = shoot {
        let speaker = world.get_resource_mut::<Loudspeaker>();
        let result = speaker.map(|mut speaker| speaker.stop_recording());
        if let Some(Err(error)) = result {
            error!("the sound of the video is not complete: {error}");
        }
        tell(world, format!("{count} pictures in {}", folder.display()));
    }
}
// ANCHOR_END: begin

// ANCHOR: take
/// Takes the pictures. The camera of the program sees them when this frame is drawn.
/// C++: `Orbiter::CaptureVideoFrame`.
pub(crate) fn take(world: &mut World) {
    let (path, hides) = match world.resource::<Shoot>().clone() {
        Shoot::Nothing => {
            world.resource_mut::<Curtain>().set_if_neq(Curtain(false));
            return;
        }
        // Now the news can no longer come into the picture.
        Shoot::Taken(path) => {
            world.insert_resource(Shoot::Nothing);
            return tell(world, format!("Saved as {}", path.display()));
        }
        Shoot::One { path, hides } => {
            world.insert_resource(Shoot::Taken(path.clone()));
            (path, hides)
        }
        Shoot::Many {
            folder,
            hides,
            has_film,
            ..
        } => {
            let keys = world.get_resource::<ButtonInput<KeyCode>>();
            let is_enough = keys.is_some_and(|keys| keys.just_pressed(KeyCode::Escape));
            if is_enough || has_film && !world.contains_resource::<Film>() {
                return stop(world);
            }
            if world.resource::<Paused>().0 {
                return;
            }
            let Shoot::Many { count, .. } = &mut *world.resource_mut::<Shoot>() else {
                return;
            };
            *count += 1;
            (folder.join(format!("{count:05}.png")), hides)
        }
    };
    world.resource_mut::<Curtain>().set_if_neq(Curtain(hides));
    let camera = camera(world);
    world.spawn(camera).observe(save_to_disk(path));
}
// ANCHOR_END: take

/// Takes a picture of the window, or of the image into which the program draws for a
/// script.
fn camera(world: &World) -> Screenshot {
    #[cfg(feature = "screenshots")]
    if let Some(canvas) = world.get_resource::<crate::offscreen::Canvas>() {
        return Screenshot(canvas.0.clone());
    }
    let _ = world;
    Screenshot::primary_window()
}

pub(crate) fn plugin(app: &mut App) {
    app.init_flight_resource::<Shoot>()
        .init_flight_resource::<Curtain>()
        .add_systems(
            Update,
            take.after(crate::control::Fly)
                .run_if(resource_exists::<Current>),
        );
}
