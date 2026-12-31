//! Flights that are recorded, and recordings that are shown.
//!
//! Port of: Src/Orbiter/Orbiter.cpp, Src/Orbiter/FlightRecorder.cpp,
//!   Src/Orbiter/GraphicsAPI.cpp

use std::path::{Path, PathBuf};
use std::{fs, mem};

use bevy::prelude::*;
use orbiter_core::blocks::describe;
use orbiter_core::recording::files::FLIGHTS;
use orbiter_core::recording::{Cut, Event, Recording};
use orbiter_sim::playback::{self, Caption, Film};
use orbiter_sim::recorder::{self, Recorder, Wishes};
use orbiter_sim::session::{BeginFlight, FlightResources, OfFlight};
use orbiter_view::globes::Pictures;
use orbiter_view::saving;

use crate::control::{Fly, tell};
use crate::logbook::{SCENARIOS, SaveError, check_name};
use crate::stage::{self, Current, Flights};
use crate::work;

// ANCHOR: name
/// The folder for the scenarios that show recorded flights. C++: `SavePlaybackScn`.
const PLAYBACK: &str = "Playback";

/// The name that the pilot wants for the next recording.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct FilmName(pub(crate) Option<String>);

/// The name that a recording will get: the one that somebody wants, or that of the
/// flight. If no file can have the first name, the recording gets the second, so that
/// nobody loses it. A number behind it makes it a new one.
// DIVERGES: the original asks whether it shall overwrite the old recording.
pub(crate) fn next_name(world: &World) -> Option<String> {
    let places = world.get_resource::<Flights>()?.0.as_ref()?;
    let wanted = world
        .get_resource::<FilmName>()
        .and_then(|name| name.0.as_deref())
        .map(str::trim);
    let flight = world.get_resource::<Current>().map(Current::kind);
    let mut names = [wanted, flight].into_iter().flatten();
    let name = names.find(|name| check_name(name).is_ok());
    let name = name.unwrap_or("Flight");
    let is_free = |name: &String| {
        let [scenario, flight] = files(places.flights(), name);
        !scenario.exists() && !flight.exists()
    };
    let numbered = (2..).map(|number| format!("{name} {number}"));
    std::iter::once(name.to_owned())
        .chain(numbered)
        .find(is_free)
}

/// The scenario of a recording, and the folder with everything else.
fn files(flights: &Path, name: &str) -> [PathBuf; 2] {
    let scenario = format!("{SCENARIOS}/{PLAYBACK}/{name}.scn");
    [flights.join(scenario), flights.join(FLIGHTS).join(name)]
}
// ANCHOR_END: name

// ANCHOR: toggle
/// Begins to record, or ends what is going on: a recording or a film.
/// C++: `Orbiter::ToggleRecorder`, `EndPlayback`.
pub(crate) fn toggle(world: &mut World) {
    if world.contains_resource::<Film>() {
        // `watch` tells the pilot that it is over.
        playback::stop(world);
    } else if world.contains_resource::<Recorder>() {
        stop(world);
    } else {
        start(world);
    }
}

fn start(world: &mut World) {
    if let Err(mistake) = recorder::start(world) {
        return tell(world, format!("Not possible: {mistake}"));
    }
    // The film will begin with the view that the pilot has now.
    if let Some(scenario) = world
        .get_resource::<Recorder>()
        .map(|it| it.scenario.clone())
    {
        let scenario = saving::save(world, &scenario);
        world.resource_mut::<Recorder>().scenario = scenario;
    }
    tell(world, "Recording".to_owned());
}

/// Ends the recording and writes its files, if somebody is recording.
pub(crate) fn stop(world: &mut World) {
    let name = next_name(world);
    let places = world.resource::<Flights>().0.clone();
    let Some((scenario, recording)) = recorder::stop(world) else {
        return;
    };
    let (Some(places), Some(name)) = (places, name) else {
        return;
    };
    let news = match save(places.flights(), &name, &scenario, &recording) {
        Ok(()) => format!("Recorded as {PLAYBACK}/{name}"),
        Err(error) => format!("Not saved: {error}"),
    };
    info!("{news}");
    tell(world, news);
    world.insert_resource(FilmName::default());
}

fn save(
    flights: &Path,
    name: &str,
    scenario: &str,
    recording: &Recording,
) -> Result<(), SaveError> {
    check_name(name)?;
    let [path, folder] = files(flights, name);
    recording.write(&folder)?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let description = format!("A recorded flight of {:.0} seconds.", recording.end());
    fs::write(path, describe(scenario, &description))?;
    Ok(())
}
// ANCHOR_END: toggle

// ANCHOR: watch
/// Does what a film wants from the program, and tells the pilot when it is over.
fn watch(world: &mut World, mut was_there: Local<bool>) {
    let film = world.get_resource_mut::<Film>();
    let is_there = film.is_some();
    if let Some(mut film) = film {
        let cuts = film.take_cuts();
        let wants_end = mem::take(&mut film.wants_end);
        for cut in cuts {
            match cut {
                Cut::Preset(number) => work::recall(world, number),
                Cut::Set(preset) => work::look(world, preset.0),
            }
        }
        if wants_end {
            stage::leave(world);
        }
    }
    let is_over = mem::replace(&mut *was_there, is_there) && !is_there;
    if is_over && world.contains_resource::<Current>() {
        tell(
            world,
            "The film is over, and you have the controls".to_owned(),
        );
    }
}
// ANCHOR_END: watch

// ANCHOR: caption
/// The text of a film on the screen. C++: `ScreenAnnotation`.
#[derive(Component, Default)]
struct CaptionText(Caption);

fn build(mut commands: Commands) {
    commands.spawn((CaptionText::default(), OfFlight));
}

/// Shows what the film has to say.
fn write_caption(
    film: Option<Res<Film>>,
    wishes: Res<Wishes>,
    text: Single<(Entity, &mut CaptionText)>,
    mut commands: Commands,
) {
    let (entity, mut old) = text.into_inner();
    let shown = film.filter(|_| wishes.0.notes);
    let shown = shown.map(|film| film.caption.clone()).unwrap_or_default();
    if old.0 != shown {
        commands.entity(entity).insert(written(&shown));
        old.0 = shown;
    }
}

/// How a text over the picture looks. C++: `ScreenAnnotation::Render`.
pub(crate) fn written(caption: &Caption) -> impl Bundle + use<> {
    /// The height of the letters as a part of the height of the window, in percent.
    const HEIGHT: f64 = 1.15 * 100.0 / 35.0;
    let [left, top, right, _] = caption.place.map(|part| 100.0 * part as f32);
    let [red, green, blue] = caption.color.map(|part| part as f32);
    let light = Srgba::rgb(red, green, blue);
    (
        // Two spaces begin a new line.
        Text(caption.text.replace("  ", "\n")),
        TextFont {
            font_size: FontSize::Vh((HEIGHT * caption.size) as f32),
            ..default()
        },
        TextColor(light.into()),
        TextShadow {
            offset: Vec2::ONE,
            color: (light * 0.5).with_alpha(1.0).into(),
        },
        Node {
            position_type: PositionType::Absolute,
            left: percent(left),
            top: percent(top),
            width: percent(right - left),
            ..default()
        },
        // Behind the boxes and the buttons.
        GlobalZIndex(-1),
    )
}
// ANCHOR_END: caption

// ANCHOR: cues
/// Exchanges the events of the film that is running, and those in its file. If the film is
/// one of the original, the pilot gets a copy.
/// C++: `DlgPlaybackEditor::SaveEventFile`.
pub(crate) fn save_cues(world: &mut World, events: Vec<(f64, Event)>) {
    let name = world
        .get_resource::<Current>()
        .and_then(|it| it.film.clone());
    let places = world.resource::<Flights>().0.clone();
    let (Some(name), Some(places)) = (name, places) else {
        return;
    };
    let [_, folder] = files(places.flights(), &name);
    let copy = || {
        if folder.is_dir() {
            return Ok(());
        }
        let orbiter = world.get_resource::<Pictures>();
        let film =
            orbiter.and_then(|Pictures(orbiter)| Recording::read(orbiter, &name));
        film.map_or(Ok(()), |film| film.write(&folder))
    };
    let result = copy().and_then(|()| Recording::write_events(&events, &folder));
    let news = match result {
        Ok(()) => format!("Saved for {name}"),
        Err(error) => format!("Not saved: {error}"),
    };
    let clock = world.resource::<orbiter_sim::Clock>().clone();
    if let Some(mut film) = world.get_resource_mut::<Film>() {
        film.set_events(events, &clock);
    }
    tell(world, news);
}
// ANCHOR_END: cues

pub(crate) fn plugin(app: &mut App) {
    app.init_flight_resource::<FilmName>()
        .add_systems(BeginFlight, build)
        .add_systems(Update, (watch.after(Fly), write_caption).chain());
}

#[cfg(test)]
mod tests {
    use orbiter_core::settings::View;

    use super::*;
    use crate::places::Places;

    #[test]
    fn a_bad_name_costs_nobody_a_recording() {
        let mut world = World::new();
        let places = Places::below("/nowhere");
        world.insert_resource(Flights(Some(places)));
        let mut name = |wanted: &str, flight: &str| {
            world.insert_resource(FilmName(Some(wanted.to_owned())));
            let flight = Current::new(flight.to_owned(), None, View::default());
            world.insert_resource(flight);
            next_name(&world).expect("a name")
        };
        assert_eq!(name(" To the Moon ", "Docked at ISS"), "To the Moon");
        assert_eq!(name("", "Docked at ISS 0003"), "Docked at ISS");
        assert_eq!(name("ISS/Moon", "Docked at ISS"), "Docked at ISS");
        // A file outside of our folders can have a name that we do not give.
        assert_eq!(name("12:30", ".hidden"), "Flight");
    }
}
