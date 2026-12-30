//! What the windows over the scene can ask for, and how the world answers.
//!
//! Port of: Src/Orbiter/DlgCamera.cpp, Src/Orbiter/DlgTacc.cpp, Src/Orbiter/DlgFocus.cpp,
//!   Src/Plugin/ScnEditor/Editor.cpp
//!
//! In the original every dialog changes the world by itself.

use bevy::prelude::*;
use orbiter_core::camera::{Aperture, GroundObserver, Preset, Setting, TrackMode};
use orbiter_core::recording::Event;
use orbiter_core::settings::Settings;
use orbiter_sim::celestials::Rotation;
use orbiter_sim::editing::{self, Edit, Obstacle};
use orbiter_sim::hud::HeadUp;
use orbiter_sim::jump::{Moves, jump};
use orbiter_sim::playback::{self, decides_warp};
use orbiter_sim::{Clock, session};
use orbiter_view::camera::{CurrentView, Observer, Tie, tie_to};
use orbiter_view::input::Tool;
use orbiter_view::lines::Shown;
use orbiter_view::quality::Quality;
use orbiter_view::saving::{self, Presets};

use crate::choices::Choices;
use crate::control::{board, tell};
use crate::desk::Desk;
use crate::films::{self, FilmName};
use crate::logbook;
use crate::orrery::find;
use crate::pictures::{self, Wanted};
use crate::stage::{self, Flights};

// ANCHOR: work
/// Something that a window asks for.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Work {
    /// Shows the menu, or hides it.
    Menu,
    /// Opens a window, or closes it.
    Open(Tool),
    /// Lets the time go so many times faster. C++: `Orbiter::SetWarpFactor`.
    Speed(f64),
    /// Goes to a date in terrestrial time. C++: `PlanetarySystem::Timejump`.
    Jump(f64, Moves),
    /// Sits down in another ship.
    Board(Entity),
    /// Follows the target of the camera in another way.
    Follow(TrackMode, Option<Entity>),
    /// Puts the camera on the ground of a body.
    Stand(Entity, GroundObserver),
    /// Whether a camera on the ground looks wherever somebody turns it, and no longer at
    /// its target.
    LetGo(bool),
    /// Changes the field of view.
    Widen(Aperture),
    /// Remembers the view.
    KeepView,
    /// Comes back to a view.
    Recall(usize),
    /// Forgets a view.
    ForgetView(usize),
    /// Changes a ship.
    Edit(Entity, Edit),
    /// Makes a ship with this name and of this class.
    Create(String, String),
    /// Takes a ship out of the world.
    Remove(Entity),
    /// Uses these settings from now on.
    Use(Box<Settings>),
    /// Saves the flight under this name.
    SaveAs(String),
    /// Begins to record, or ends the recording or the film.
    /// C++: `Orbiter::ToggleRecorder`.
    Record,
    /// The name for the next recording.
    NameFilm(String),
    /// Changes what a film does besides moving ships.
    SaveCues(Vec<(f64, Event)>),
    /// Takes one picture, or begins with many.
    Picture(Wanted),
    /// Ends them.
    NoPictures,
}
// ANCHOR_END: work

// ANCHOR: carry_out
/// Does what a window asks for. If something is in the way, the pilot reads why.
pub(crate) fn carry_out(world: &mut World, work: Work) {
    match work {
        Work::Menu => world.resource_mut::<Desk>().toggle_menu(),
        Work::Open(tool) => world.resource_mut::<Desk>().toggle(tool),
        // C++: `Orbiter::SetWarpFactor`, which obeys only the film as well.
        Work::Speed(_) if decides_warp(world) => {}
        Work::Speed(warp) => world.resource_mut::<Clock>().set_warp(warp, 0.0),
        Work::Jump(date, moves) => jump(world, date, moves),
        Work::Board(ship) => board(world, ship),
        Work::Follow(mode, other) => tie_to(world, mode, other),
        Work::Stand(body, ground) => {
            let mut observer = world.resource_mut::<Observer>();
            observer.stand_up();
            observer.tie = Tie::Ground(body, ground);
        }
        Work::LetGo(is_free) => let_go(world, is_free),
        Work::Widen(aperture) => world.resource_mut::<Observer>().aperture = aperture,
        Work::KeepView => keep_view(world),
        Work::Recall(number) => recall(world, number),
        Work::ForgetView(number) => {
            let Presets(all) = &mut *world.resource_mut::<Presets>();
            if number < all.len() {
                all.remove(number);
            }
        }
        Work::Edit(ship, edit) => {
            let result = editing::edit(world, ship, edit);
            report(world, result);
        }
        Work::Create(name, class) => {
            let result = editing::create(world, &name, &class);
            report(world, result);
        }
        Work::Remove(ship) => {
            let result = editing::remove(world, ship);
            report(world, result);
        }
        Work::Use(settings) => make_use_of(world, *settings),
        Work::SaveAs(name) => save_as(world, &name),
        Work::Record => films::toggle(world),
        Work::NameFilm(name) => world.insert_resource(FilmName(Some(name))),
        Work::SaveCues(events) => films::save_cues(world, events),
        Work::Picture(wanted) => pictures::begin(world, wanted),
        Work::NoPictures => pictures::stop(world),
    }
}

/// Says what was in the way, if there was something.
fn report<T>(world: &mut World, result: Result<T, Obstacle>) {
    if let Err(obstacle) = result {
        tell(world, format!("Not possible: {obstacle}"));
    }
}
// ANCHOR_END: carry_out

/// A camera that is let go looks in the same direction as before.
/// C++: `Camera::SetGroundObserver_TargetLock`.
fn let_go(world: &mut World, is_free: bool) {
    let date = world.resource::<Clock>().date();
    let CurrentView(view) = *world.resource::<CurrentView>();
    let Tie::Ground(body, stands) = world.resource::<Observer>().tie else {
        return;
    };
    let Some(Rotation(spin)) = world.get::<Rotation>(body) else {
        return;
    };
    let heading = stands.heading_of(spin.attitude_at(date), view.attitude);
    let stands = GroundObserver {
        heading: is_free.then_some(heading),
        ..stands
    };
    world.resource_mut::<Observer>().tie = Tie::Ground(body, stands);
}

// ANCHOR: views
/// C++: `Camera::AddPreset`.
fn keep_view(world: &mut World) {
    let names = |thing| world.get::<Name>(thing).map(ToString::to_string);
    let setting = world.resource::<Observer>().setting(names);
    if let Some(setting) = setting {
        world.resource_mut::<Presets>().0.push(Preset(setting));
    }
}

/// C++: `Camera::RecallPreset`.
pub(crate) fn recall(world: &mut World, number: usize) {
    let preset = world.resource::<Presets>().0.get(number).cloned();
    if let Some(Preset(setting)) = preset {
        look(world, setting);
    }
}

/// Goes to a view.
pub(crate) fn look(world: &mut World, setting: Setting) {
    let find = |name: &str| find(world, name);
    let Some(target) = setting.target.as_deref().and_then(find) else {
        return tell(world, "The target of this view has gone".to_owned());
    };
    let Some(tie) = saving::tie(&setting, find) else {
        return;
    };
    let mut observer = world.resource_mut::<Observer>();
    if setting.external {
        observer.settle(target, tie, setting.aperture);
    } else {
        observer.aperture = setting.aperture;
        observer.sit_down(target);
        board(world, target);
    }
}
// ANCHOR_END: views

// ANCHOR: use
/// Tells every part of the program about new settings. Some of them count only for the next
/// flight: what was read with its files, or decided at its beginning.
fn make_use_of(world: &mut World, new: Settings) {
    session::choose(world, &new.rules, &new.physics);
    playback::choose(world, &new.recorder);
    world.insert_resource(Shown::from(&new.view));
    world.insert_resource(Quality(new.picture.clone()));
    world.resource_mut::<HeadUp>().color = new.view.head_up_color;
    let mut choices = world.resource_mut::<Choices>();
    // What the pilot sees now is compared with the beginning when the flight ends.
    choices.now = Settings {
        view: choices.now.view.clone(),
        ..new
    };
}

/// The settings, with what the pilot sees at the moment.
pub(crate) fn settings_in_use(world: &World) -> Settings {
    Settings {
        view: stage::view(world),
        ..world.resource::<Choices>().now.clone()
    }
}
// ANCHOR_END: use

fn save_as(world: &mut World, name: &str) {
    let Some(places) = world.resource::<Flights>().0.clone() else {
        return;
    };
    let news = match logbook::save_as(world, places.flights(), name) {
        Ok(()) => format!("Saved as {name}"),
        Err(error) => format!("Not saved: {error}"),
    };
    tell(world, news);
}
