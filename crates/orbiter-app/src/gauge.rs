//! What a frame costs, and who needs the time.
//!
//! Port of: Src/Plugin/Framerate/Framerate.cpp

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use bevy::prelude::*;
use bevy::render::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::render::render_resource::PollType;
use bevy::render::renderer::RenderDevice;
use bevy::render::view::prepare_windows;
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::time::TimeSystems;
use orbiter_core::timing::Durations;

use crate::options::Limits;
use crate::stage::Stage;

// ANCHOR: part
/// Something in a frame that takes time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// From one frame to the next.
    Frame,
    /// The steps of the simulation.
    Simulation,
    /// Everything in the main world, with the simulation.
    World,
    /// The renderer, which prepares the last frame in a thread of its own meanwhile.
    Picture,
    /// The renderer waits until the screen has shown an older picture.
    Screen,
    /// The graphics processor draws. This is known only if somebody waits for it.
    Card,
}

impl Part {
    pub(crate) const ALL: [Self; 6] = [
        Self::Frame,
        Self::Simulation,
        Self::World,
        Self::Picture,
        Self::Screen,
        Self::Card,
    ];
}

impl fmt::Display for Part {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Self::Frame => "a frame",
            Self::Simulation => "the simulation",
            Self::World => "the main world",
            Self::Picture => "the renderer",
            Self::Screen => "waiting for the screen",
            Self::Card => "the graphics processor",
        })
    }
}
// ANCHOR_END: part

// ANCHOR: gauge
/// How long the last frames have taken.
#[derive(Resource)]
pub(crate) struct Gauge {
    parts: [Durations; Part::ALL.len()],
    /// The beginning of this frame.
    began: Option<Instant>,
    /// So many frames do not count yet.
    early: u32,
}

impl Gauge {
    /// So many frames are in the window. C++: `NDATA`.
    pub(crate) const FRAMES: usize = 256;

    /// In the first pictures of a flight, the renderer makes its programs and textures.
    const EARLY: u32 = 120;

    /// A gauge that remembers so many frames.
    pub(crate) fn new(most: usize) -> Self {
        Self {
            parts: Part::ALL.map(|_| Durations::new(most)),
            began: None,
            early: 0,
        }
    }

    /// The durations of a part.
    pub(crate) fn of(&self, part: Part) -> &Durations {
        &self.parts[part as usize]
    }

    /// Notes how long a part has taken in this frame, in seconds.
    pub(crate) fn note(&mut self, part: Part, seconds: f64) {
        if self.early == 0 {
            self.parts[part as usize].push(seconds);
        }
    }
}
// ANCHOR_END: gauge

// ANCHOR: letters
/// What the renderer has measured, and nobody has read yet.
#[derive(Resource, Clone, Default)]
struct Letterbox(Arc<Mutex<Vec<(Part, f64)>>>);

impl Letterbox {
    fn open(&self) -> MutexGuard<'_, Vec<(Part, f64)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Notes the last frame and begins the next one.
fn begin(mut gauge: ResMut<Gauge>, letters: Res<Letterbox>) {
    let now = Instant::now();
    let before = gauge.began.replace(now);
    if let Some(before) = before {
        gauge.note(Part::Frame, (now - before).as_secs_f64());
    }
    for (part, seconds) in letters.open().drain(..) {
        gauge.note(part, seconds);
    }
    gauge.early = gauge.early.saturating_sub(1);
}

/// Notes how long the main world has worked.
fn end(mut gauge: ResMut<Gauge>) {
    if let Some(began) = gauge.began {
        gauge.note(Part::World, began.elapsed().as_secs_f64());
    }
}
// ANCHOR_END: letters

// ANCHOR: table
/// The times as a table, in milliseconds.
impl fmt::Display for Gauge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let count = self.of(Part::Frame).iter().len();
        let title = format!("{count} frames, in ms");
        write!(f, "{title:24}{:>9}{:>9}{:>9}", "typical", "99 %", "worst")?;
        for part in Part::ALL {
            let times = [0.5, 0.99, 1.0].map(|share| self.of(part).within(share));
            if let [Some(typical), Some(most), Some(worst)] = times {
                write!(f, "\n{part:24}")?;
                for seconds in [typical, most, worst] {
                    write!(f, "{:9.3}", seconds * 1e3)?;
                }
            }
        }
        Ok(())
    }
}
// ANCHOR_END: table

// ANCHOR: watch
/// Whether somebody wants a table at the end. Then the renderer waits for the graphics
/// processor after every picture, because there is no other way to know when it is done.
#[derive(Resource, ExtractResource, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[extract_app(RenderApp)]
struct Waits(bool);

/// The clock of the renderer. It stops while the renderer waits for somebody else.
#[derive(Resource)]
struct Watch {
    began: Instant,
    stopped: Instant,
    waited: f64,
}

impl Watch {
    fn new() -> Self {
        let now = Instant::now();
        Self {
            began: now,
            stopped: now,
            waited: 0.0,
        }
    }

    /// The end of a pause, and how long it was.
    fn go_on(&mut self) -> f64 {
        let pause = self.stopped.elapsed().as_secs_f64();
        self.waited += pause;
        pause
    }
}

fn start(mut watch: ResMut<Watch>) {
    *watch = Watch::new();
}

fn stop(mut watch: ResMut<Watch>) {
    watch.stopped = Instant::now();
}

fn after_screen(mut watch: ResMut<Watch>, letters: Res<Letterbox>) {
    letters.open().push((Part::Screen, watch.go_on()));
}

fn wait_for_card(
    waits: Option<Res<Waits>>,
    card: Res<RenderDevice>,
    mut watch: ResMut<Watch>,
    letters: Res<Letterbox>,
) {
    if waits.is_some_and(|waits| waits.0) {
        watch.stopped = Instant::now();
        // If the device is lost, Bevy will say so.
        let _ = card.poll(PollType::wait_indefinitely());
        letters.open().push((Part::Card, watch.go_on()));
    }
}

fn finish(watch: Res<Watch>, letters: Res<Letterbox>) {
    let all = watch.began.elapsed().as_secs_f64();
    letters.open().push((Part::Picture, all - watch.waited));
}
// ANCHOR_END: watch

/// Begins to measure a new flight.
fn reset(limits: Res<Limits>, mut commands: Commands) {
    let most = if limits.times {
        usize::MAX
    } else {
        Gauge::FRAMES
    };
    commands.insert_resource(Waits(limits.times));
    commands.insert_resource(Gauge {
        early: Gauge::EARLY,
        ..Gauge::new(most)
    });
}

/// Prints the table at the end of a flight, if somebody wants it.
pub(crate) fn tell(world: &World) {
    if world.resource::<Limits>().times {
        println!("{}", world.resource::<Gauge>());
    }
}

pub(crate) fn plugin(app: &mut App) {
    let letters = Letterbox::default();
    app.insert_resource(Gauge::new(Gauge::FRAMES))
        .insert_resource(letters.clone())
        .add_plugins(ExtractResourcePlugin::<Waits>::default())
        .add_systems(First, begin.before(TimeSystems))
        .add_systems(Last, end)
        .add_systems(OnEnter(Stage::Flight), reset);
    let Some(renderer) = app.get_sub_app_mut(RenderApp) else {
        return;
    };
    renderer
        .insert_resource(letters)
        .insert_resource(Watch::new())
        .add_systems(
            Render,
            (
                start.before(RenderSystems::ExtractCommands),
                stop.in_set(RenderSystems::PrepareViews)
                    .before(prepare_windows),
                after_screen
                    .in_set(RenderSystems::PrepareViews)
                    .after(prepare_windows),
                wait_for_card
                    .after(RenderSystems::Render)
                    .before(RenderSystems::Cleanup),
                finish.after(RenderSystems::PostCleanup),
            ),
        );
}
