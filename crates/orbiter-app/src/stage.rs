//! What the program does at the moment, and the way from the Launchpad into a flight
//! and back.
//!
//! Port of: Src/Orbiter/Orbiter.cpp
//!
//! The original is a dialog that opens a second window for every flight, and hides
//! itself. Here one window has several states.

use bevy::prelude::*;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use orbiter_core::files::{Installation, TextFile};
use orbiter_core::recording::Recording;
use orbiter_core::settings::{Settings, View};
use orbiter_sim::hud::HeadUp;
use orbiter_sim::loading::{LoadError, Loaded};
use orbiter_sim::recorder::Wishes;
use orbiter_sim::{Clock, session};
use orbiter_view::globes::Pictures;
use orbiter_view::lines::Shown;

use crate::choices::Choices;
use crate::control::{Fly, Paused};
use crate::films;
use crate::gauge;
use crate::logbook::{self, Choice};
use crate::options::{Limits, Start};
use crate::orrery;
use crate::panel::Bare;
use crate::pictures;
use crate::places::Places;

// ANCHOR: stage
/// What the program does at the moment.
#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) enum Stage {
    /// Somebody chooses a flight.
    #[default]
    Launchpad,
    /// The files of a flight are read.
    Loading,
    /// Somebody flies.
    Flight,
    /// The Earth and the Moon, for people without the original's files.
    FirstLight,
}
// ANCHOR_END: stage

/// The folder with saved flights.
#[derive(Resource, Clone, Debug, Default)]
pub(crate) struct Flights(pub(crate) Option<Places>);

impl Flights {
    /// The folder as an installation, which has scenarios, too.
    pub(crate) fn installation(&self) -> Option<Installation> {
        let places = self.0.as_ref()?;
        Some(Installation::new(places.flights()))
    }
}

// ANCHOR: loading
/// A flight whose files are being read.
#[derive(Resource)]
pub(crate) struct Departure {
    /// What somebody has chosen.
    pub(crate) choice: Choice,
    files: Task<Result<Loaded, LoadError>>,
}

/// A flight that can begin.
#[derive(Resource)]
pub(crate) struct Ready {
    pub(crate) loaded: Loaded,
    pub(crate) name: String,
    /// What the command line says about the beginning.
    pub(crate) start: Start,
}

/// Why the last flight did not begin.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Trouble(pub(crate) Option<String>);

// ANCHOR: depart
/// Begins to read the files of a flight. C++: `Orbiter::Launch`.
pub(crate) fn depart(world: &mut World, choice: Choice) {
    let Some(Pictures(orbiter)) = world.get_resource().cloned() else {
        return;
    };
    let flights = world.resource::<Flights>().installation();
    let settings = world.resource::<Choices>().now.clone();
    world.resource_mut::<Trouble>().0 = None;
    let wanted = choice.clone();
    let files = AsyncComputeTaskPool::get().spawn(async move {
        let file = wanted.read(&orbiter, flights.as_ref())?;
        load(&orbiter, flights.as_ref(), file, &settings)
    });
    world.insert_resource(Departure { choice, files });
    world.resource_mut::<NextState<Stage>>().set(Stage::Loading);
}

/// Reads everything that belongs to a scenario. If it shows a recorded flight, one of the
/// pilot goes before one of the original with the same name.
pub(crate) fn load(
    orbiter: &Installation,
    flights: Option<&Installation>,
    file: TextFile,
    settings: &Settings,
) -> Result<Loaded, LoadError> {
    let mut loaded =
        Loaded::with_rules(orbiter, file, &settings.rules, &settings.physics)?;
    let own = loaded.film_name.as_deref().zip(flights);
    let own = own.and_then(|(name, flights)| Recording::read(flights, name));
    if own.is_some() {
        loaded.film = own;
    }
    Ok(loaded)
}
// ANCHOR_END: depart

/// Back to the Launchpad before the flight has begun. Nobody will ask for the files again.
pub(crate) fn cancel(world: &mut World) {
    world.remove_resource::<Departure>();
    world
        .resource_mut::<NextState<Stage>>()
        .set(Stage::Launchpad);
}

// ANCHOR: wait
/// Waits for the files.
fn wait(world: &mut World) {
    if let Some(mut departure) = world.get_resource_mut::<Departure>() {
        let Some(result) = check_ready(&mut departure.files) else {
            return;
        };
        let name = departure.choice.name().to_owned();
        world.remove_resource::<Departure>();
        match result {
            Ok(loaded) => world.insert_resource(Ready {
                loaded,
                name,
                start: Start::default(),
            }),
            Err(error) => {
                world.resource_mut::<Trouble>().0 = Some(error.to_string());
            }
        }
    }
    // The command line can bring a flight that is ready already.
    let next = if world.contains_resource::<Ready>() {
        Stage::Flight
    } else {
        Stage::Launchpad
    };
    world.resource_mut::<NextState<Stage>>().set(next);
}
// ANCHOR_END: wait
// ANCHOR_END: loading

// ANCHOR: flight
/// The flight that is going on.
#[derive(Resource, Clone, Debug)]
pub(crate) struct Current {
    /// The name of its scenario.
    pub(crate) name: String,
    /// The name of the recording that it shows at the beginning, if it does.
    pub(crate) film: Option<String>,
    /// The real time since it began, in seconds. C++: `TimeData::SysT0`.
    real_time: f64,
    /// The number of pictures since then. C++: `TimeData::framecount`.
    frames: u64,
    /// What the pilot saw at the beginning.
    view: View,
}

impl Current {
    /// A flight that has just begun.
    pub(crate) fn new(name: String, film: Option<String>, view: View) -> Self {
        Self {
            name,
            film,
            real_time: 0.0,
            frames: 0,
            view,
        }
    }

    /// The name of the flight without what the logbook has added to it.
    pub(crate) fn kind(&self) -> &str {
        match logbook::original_name(&self.name) {
            logbook::LAST => "Flight",
            name => name,
        }
    }
}

/// What the pilot sees at the moment.
pub(crate) fn view(world: &World) -> View {
    let shown = *world.resource::<Shown>();
    View {
        orbits: shown.orbits,
        names: shown.names,
        planetarium: shown.sky,
        places: shown.places,
        forces: shown.forces,
        axes: shown.axes,
        head_up_color: world.resource::<HeadUp>().color,
    }
}

/// Fills the world. C++: `Orbiter::CreateRenderWindow`.
fn begin(world: &mut World) {
    let Some(ready) = world.remove_resource::<Ready>() else {
        return;
    };
    let settings = world.resource::<Choices>().now.clone();
    let limits = world.resource::<Limits>();
    // Whoever waits for the end of a flight does not want to wait for its beginning.
    let ends_alone = limits.time.is_some() || limits.frames.is_some();
    let paused = ready.start.paused;
    let paused = paused.unwrap_or(settings.rules.start_paused && !ends_alone);
    world.insert_resource(Bare(ready.start.bare));
    world.insert_resource(Wishes(settings.recorder.clone()));
    let film = ready.loaded.film_name.clone();
    if let Some(name) = film.as_ref().filter(|_| ready.loaded.film.is_none()) {
        warn!("the recorded flight `{name}` is not there");
    }
    orrery::open(world, ready.loaded, &ready.start, &settings);
    world.insert_resource(Paused(paused));
    let view = view(world);
    world.insert_resource(Current::new(ready.name, film, view));
}

/// Ends the flight when it has reached its limit. C++: `Orbiter::SessionLimitReached`.
fn check_limits(
    limits: Res<Limits>,
    clock: Res<Clock>,
    time: Res<Time<Real>>,
    mut current: ResMut<Current>,
    mut commands: Commands,
) {
    current.frames += 1;
    current.real_time += time.delta_secs_f64();
    if limits.are_reached(clock.now(), current.real_time, current.frames) {
        commands.queue(leave);
    }
}

/// Ends the flight, and the program with it if the command line says so.
pub(crate) fn leave(world: &mut World) {
    if world.resource::<Limits>().exit {
        // The flight ends in `close`.
        world.write_message(AppExit::Success);
    } else {
        let mut next = world.resource_mut::<NextState<Stage>>();
        next.set(Stage::Launchpad);
    }
}

/// Saves the flight and empties the world. C++: `Orbiter::CloseSession`.
fn finish(world: &mut World) {
    films::stop(world);
    pictures::stop(world);
    let Some(current) = world.remove_resource::<Current>() else {
        return;
    };
    gauge::tell(world);
    let mut attempts = Vec::new();
    if let Some(places) = world.resource::<Flights>().0.clone() {
        attempts.push(logbook::save_last(world, places.flights()));
    }
    if let Some(path) = world.resource::<Limits>().save.clone() {
        attempts.push(logbook::save(world, &path, "Saved at the end of a flight."));
    }
    for error in attempts.into_iter().filter_map(Result::err) {
        error!("the flight could not be saved: {error}");
    }
    // Whatever the pilot has switched on or off is still so next time.
    let settings = |view| Settings {
        view,
        ..Settings::default()
    };
    let [before, now] = [current.view, view(world)].map(settings);
    let mut choices = world.resource_mut::<Choices>();
    choices.now = choices.now.updated(&before, &now);
    session::end(world);
}
// ANCHOR_END: flight

// ANCHOR: close
/// Does before the end of the program what cannot wait.
fn close(world: &mut World) {
    if world.resource::<Messages<AppExit>>().is_empty() {
        return;
    }
    finish(world);
    if let Err(error) = world.run_system_cached(write_choices) {
        error!("{error}");
    }
}
// ANCHOR_END: close

/// Writes the settings, if somebody has changed them.
pub(crate) fn write_choices(mut choices: ResMut<Choices>) {
    if let Err(error) = choices.write() {
        error!("the settings could not be saved: {error}");
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.init_state::<Stage>()
        .init_resource::<Trouble>()
        .init_resource::<Flights>()
        .init_resource::<Limits>()
        .add_systems(Update, wait.run_if(in_state(Stage::Loading)))
        .add_systems(OnEnter(Stage::Flight), begin)
        .add_systems(OnExit(Stage::Flight), (finish, write_choices).chain())
        .add_systems(
            Update,
            check_limits.after(Fly).run_if(resource_exists::<Current>),
        )
        .add_systems(Last, close);
}

#[cfg(test)]
mod tests {
    use std::{env, fs, process};

    use orbiter_view::sound::Loudspeaker;

    use super::*;
    use crate::pictures::Shoot;

    #[test]
    fn a_video_ends_with_the_flight() {
        let home = env::temp_dir().join(format!("orbiter-video-{}", process::id()));
        fs::create_dir_all(&home).expect("a folder");
        let mut speaker = Loudspeaker::None;
        speaker.record(&home.join("sound.wav")).expect("a file");
        let mut world = World::new();
        world.init_resource::<Time<Real>>();
        world.init_resource::<Flights>();
        world.insert_resource(speaker);
        world.insert_resource(Shoot::Many {
            folder: home.clone(),
            hides: false,
            rate: 30.0,
            count: 0,
            has_film: false,
        });
        finish(&mut world);
        assert!(matches!(world.resource::<Shoot>(), Shoot::Nothing));
        assert!(matches!(world.resource::<Loudspeaker>(), Loudspeaker::None));
        fs::remove_dir_all(home).expect("our own folder");
    }
}
