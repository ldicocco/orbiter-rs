//! The Launchpad: the window in which somebody chooses a flight, changes the settings, and
//! learns what is wrong.
//!
//! Port of: Src/Orbiter/Launchpad.cpp

mod pages;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use bevy::camera::visibility::RenderLayers;
use bevy::camera::{CameraOutputMode, ClearColorConfig};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::render_resource::BlendState;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use bevy::window::{FileDragAndDrop, PresentMode, PrimaryWindow, WindowMode};
use bevy_egui::egui::{self, LayerId, UiBuilder};
use bevy_egui::{
    EguiContexts, EguiGlobalSettings, EguiPlugin, EguiPrimaryContextPass,
    PrimaryEguiContext,
};
use orbiter_core::catalog::{Folder, Preview};
use orbiter_core::config::Config;
use orbiter_core::description;
use orbiter_core::files::Installation;
use orbiter_view::globes::Pictures;

use crate::choices::Choices;
#[cfg(feature = "screenshots")]
use crate::desk;
use crate::desk::Desk;
use crate::extensions;
use crate::joystick::Devices;
use crate::logbook::{self, Choice, LAST, SCENARIOS};
use crate::places;
use crate::stage::{self, Departure, Flights, Stage, Trouble, write_choices};
use pages::{Form, Page, Request, Shelf};

pub(crate) use pages::settings_page;

/// What the widgets change, and what the pages show.
#[derive(Resource, Default)]
struct Launchpad {
    form: Form,
    shelf: Shelf,
    /// Looks into all scenarios for ships that we do not have.
    search: Option<Task<BTreeSet<String>>>,
}

// ANCHOR: camera
/// Marks the camera that draws windows and buttons over everything else.
#[derive(Component)]
struct Glass;

/// This camera sees nothing of the scene. It draws only what egui gives it, and leaves the
/// rest of the picture as it is.
fn spawn_glass(mut settings: ResMut<EguiGlobalSettings>, mut commands: Commands) {
    // Otherwise the first camera would get the windows, and that is the one of a flight.
    settings.auto_create_primary_context = false;
    commands.spawn((
        Glass,
        PrimaryEguiContext,
        Camera2d,
        RenderLayers::none(),
        Camera {
            order: 2,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            output_mode: CameraOutputMode::Write {
                blend_state: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                clear_color: ClearColorConfig::None,
            },
            ..default()
        },
    ));
}

/// Without windows there is nothing to draw.
fn switch_glass(
    stage: Res<State<Stage>>,
    desk: Res<Desk>,
    mut camera: Single<&mut Camera, With<Glass>>,
) {
    let is_needed = match stage.get() {
        Stage::Launchpad | Stage::Loading => true,
        Stage::Flight => desk.is_busy(),
        Stage::FirstLight => false,
    };
    if camera.is_active != is_needed {
        camera.is_active = is_needed;
    }
}
// ANCHOR_END: camera

// ANCHOR: draw
/// What the pages need from the rest of the program.
#[derive(SystemParam)]
struct Office<'w> {
    launchpad: ResMut<'w, Launchpad>,
    choices: ResMut<'w, Choices>,
    trouble: Res<'w, Trouble>,
    departure: Option<Res<'w, Departure>>,
    devices: Res<'w, Devices>,
}

/// Shows the Launchpad, and answers what somebody asks for.
fn draw(
    mut contexts: EguiContexts,
    mut office: Office,
    mut commands: Commands,
) -> Result {
    let ctx = contexts.ctx_mut()?.clone();
    let place = UiBuilder::new()
        .layer_id(LayerId::background())
        .max_rect(ctx.content_rect());
    let mut ui = egui::Ui::new(ctx, "launchpad".into(), place);
    let Launchpad { form, shelf, .. } = &mut *office.launchpad;
    shelf.trouble.clone_from(&office.trouble.0);
    shelf.devices.clone_from(&office.devices.0);
    let choice = office.departure.map(|departure| departure.choice.clone());
    shelf.loading = choice.map(|choice| choice.name().to_owned());
    let mut settings = office.choices.now.clone();
    let request = pages::show(&mut ui, form, shelf, &mut settings);
    if settings != office.choices.now {
        office.choices.now = settings;
    }
    if let Some(request) = request {
        commands.queue(move |world: &mut World| answer(world, request));
    }
    Ok(())
}

/// What a script can ask for, such as the tool that takes screenshots: a word, and what it
/// is about.
#[cfg(feature = "screenshots")]
pub(crate) fn ask(world: &mut World, text: &str) {
    if desk::ask(world, text) {
        return;
    }
    let (verb, name) = text.split_once(' ').unwrap_or((text, ""));
    let request = match (verb, name) {
        ("page", name) => {
            let page = match name {
                "settings" => Page::Settings,
                "files" => Page::Files,
                _ => Page::Flights,
            };
            world.resource_mut::<Launchpad>().form.page = page;
            return;
        }
        ("search", words) => {
            let mut launchpad = world.resource_mut::<Launchpad>();
            words.clone_into(&mut launchpad.form.search);
            return;
        }
        ("select", name) => Request::Select(Choice::Original(name.to_owned())),
        ("describe", folder) => Request::Describe(folder.to_owned()),
        ("launch", _) => Request::Launch,
        _ => return,
    };
    answer(world, request);
}

/// Does what somebody asks for.
fn answer(world: &mut World, request: Request) {
    match request {
        Request::Select(choice) => {
            world.resource_mut::<Trouble>().0 = None;
            select(world, choice);
        }
        Request::Describe(folder) => describe(world, &folder),
        Request::Launch => {
            let selected = world.resource::<Launchpad>().shelf.selected.clone();
            if let Some(choice) = selected {
                stage::depart(world, choice);
            }
        }
        Request::Cancel => stage::cancel(world),
        Request::UseFolder(folder) => use_folder(world, folder),
        Request::LookAgain => {
            let data = world.resource::<Launchpad>().shelf.data.clone();
            if let Some(folder) = data {
                open_folder(world, &folder);
                // There may be other ships now.
                world.resource_mut::<Launchpad>().shelf.original = default();
            }
            take_stock(world);
        }
        Request::Import => import(world),
        Request::Keep(name) => keep(world, &name),
        Request::ClearQuicksaves => clear_quicksaves(world),
        Request::FirstLight => {
            let mut next = world.resource_mut::<NextState<Stage>>();
            next.set(Stage::FirstLight);
        }
        Request::Quit => {
            world.write_message(AppExit::Success);
        }
    }
}
// ANCHOR_END: draw

// ANCHOR: select
/// Reads what a flight says about itself. This is one small file, and the pages can wait
/// for it.
fn select(world: &mut World, choice: Choice) {
    let orbiter = world.get_resource::<Pictures>().cloned();
    let flights = world.resource::<Flights>().installation();
    let preview = orbiter.and_then(|Pictures(orbiter)| {
        let (folder, path) = choice.file(&orbiter, flights.as_ref())?;
        let preview = Preview::read(&folder, &path, &orbiter);
        Some(preview.map_err(|error| error.to_string()))
    });
    let mut launchpad = world.resource_mut::<Launchpad>();
    launchpad.shelf.selected = Some(choice);
    launchpad.shelf.preview = preview;
    launchpad.shelf.folder = None;
}

/// Reads what a folder is about. The path ends with `/`.
/// C++: `ScenarioTab::ScenarioChanged`.
fn describe(world: &mut World, path: &str) {
    let text = world.get_resource::<Pictures>().and_then(|orbiter| {
        let path = format!("{SCENARIOS}/{path}Description.txt");
        orbiter.0.read(&path).ok()
    });
    let description = text.map(|file| description::read(&file.text));
    let path = path.trim_end_matches('/');
    let name = path.rsplit('/').next().unwrap_or(path);
    let shelf = &mut world.resource_mut::<Launchpad>().shelf;
    shelf.folder = Some((name.to_owned(), description.unwrap_or_default()));
    (shelf.selected, shelf.preview) = (None, None);
}
// ANCHOR_END: select

// ANCHOR: stock
/// Looks into the folders again. After a flight there is at least one more file.
/// C++: `ScenarioTab::RefreshList`.
fn take_stock(world: &mut World) {
    let flights = world.resource::<Flights>().clone();
    let saved = flights
        .installation()
        .map(|files| Folder::read(&files, SCENARIOS));
    let add_on_folder = flights.0.as_ref().map(|places| places.add_ons());
    let own = flights.0.map(|places| {
        let folder = places.flights().join(SCENARIOS);
        vec![places.settings(), folder]
    });
    let add_ons = extensions::on_shelf(world).into_iter();
    let add_ons = add_ons.filter_map(|(folder, _)| {
        let name = folder.file_name()?.to_str()?;
        Some(name.to_owned())
    });
    let add_ons = add_ons.collect();
    let orbiter = world.get_resource::<Pictures>().cloned();
    let has_trouble = world.resource::<Trouble>().0.is_some();
    let mut launchpad = world.resource_mut::<Launchpad>();
    let shelf = &mut launchpad.shelf;
    // Whoever reads why a flight has not begun still sees which one it was.
    let wanted = shelf.selected.clone().filter(|_| has_trouble);
    shelf.saved = saved.unwrap_or_default();
    shelf.own = own.unwrap_or_default();
    (shelf.add_ons, shelf.add_on_folder) = (add_ons, add_on_folder);
    let has_last = shelf.saved.scenarios.iter().any(|name| name == LAST);
    let Some(Pictures(orbiter)) = orbiter else {
        launchpad.form.page = Page::Files;
        return;
    };
    let original = Folder::read(&orbiter, SCENARIOS);
    if original != shelf.original {
        shelf.has_old_settings = orbiter.find("Orbiter.cfg").is_ok();
        let all = original.all();
        shelf.original = original;
        launchpad.search = Some(search(orbiter, all));
    }
    // As in the original, the last flight is the first choice.
    let last = has_last.then(|| Choice::Saved(LAST.to_owned()));
    if let Some(choice) = wanted.or(last) {
        select(world, choice);
    }
}

/// Finds the scenarios with ships that we do not have, in the background.
fn search(orbiter: Installation, scenarios: Vec<String>) -> Task<BTreeSet<String>> {
    AsyncComputeTaskPool::get().spawn(async move {
        let is_doubtful = |name: &String| {
            let path = format!("{SCENARIOS}/{name}.scn");
            let preview = Preview::read(&orbiter, &path, &orbiter);
            preview.map_or(true, |preview| !preview.strangers.is_empty())
        };
        scenarios.into_iter().filter(is_doubtful).collect()
    })
}

/// Takes the result of the search.
fn mark_doubtful(mut launchpad: ResMut<Launchpad>) {
    let launchpad = launchpad.bypass_change_detection();
    if let Some(found) = launchpad.search.as_mut().and_then(check_ready) {
        launchpad.shelf.doubtful = found;
        launchpad.search = None;
    }
}
// ANCHOR_END: stock

// ANCHOR: folder
/// Uses the files in this folder from now on, if they are the right ones.
fn use_folder(world: &mut World, folder: PathBuf) {
    if !places::has_files(&folder) {
        let folder = folder.display();
        let trouble = format!("The files of Orbiter are not in {folder}.");
        world.resource_mut::<Trouble>().0 = Some(trouble);
        return;
    }
    world.resource_mut::<Trouble>().0 = None;
    world.resource_mut::<Choices>().now.folders.data = Some(folder.clone());
    open_folder(world, &folder);
    take_stock(world);
    world.resource_mut::<Launchpad>().form.page = Page::Flights;
}

/// Makes the files in this folder known to all parts of the program.
pub(crate) fn open_folder(world: &mut World, folder: &Path) {
    let orbiter = extensions::installation(world, folder);
    world.insert_resource(Pictures(orbiter));
    world.resource_mut::<Launchpad>().shelf.data = Some(folder.to_owned());
}

/// Remembers where the program has looked for the files in vain.
pub(crate) fn miss_folders(world: &mut World, searched: Vec<PathBuf>) {
    world.resource_mut::<Launchpad>().shelf.searched = searched;
}

/// Somebody has dropped a folder onto the window.
fn take_dropped(mut dropped: MessageReader<FileDragAndDrop>, mut commands: Commands) {
    for message in dropped.read() {
        if let FileDragAndDrop::DroppedFile { path_buf, .. } = message {
            let request = Request::UseFolder(path_buf.clone());
            commands.queue(move |world: &mut World| answer(world, request));
        }
    }
}
// ANCHOR_END: folder

/// Takes over the settings of the original.
fn import(world: &mut World) {
    let Some(Pictures(orbiter)) = world.get_resource().cloned() else {
        return;
    };
    let mut choices = world.resource_mut::<Choices>();
    let trouble = match orbiter.read("Orbiter.cfg") {
        Ok(file) => {
            let result = choices.now.import(&Config::parse(&file.text));
            result.err().map(|mistake| file.wrong(mistake).to_string())
        }
        Err(error) => Some(error.to_string()),
    };
    world.resource_mut::<Trouble>().0 = trouble;
}

/// Copies the selected flight, and selects the copy.
fn keep(world: &mut World, name: &str) {
    let selected = world.resource::<Launchpad>().shelf.selected.clone();
    let places = world.resource::<Flights>().0.clone();
    let (Some(Choice::Saved(saved)), Some(places)) = (selected, places) else {
        return;
    };
    match logbook::keep(&saved, places.flights(), name) {
        Ok(name) => {
            world.resource_mut::<Trouble>().0 = None;
            take_stock(world);
            select(world, Choice::Saved(name));
            world.resource_mut::<Launchpad>().form.name.clear();
        }
        Err(error) => {
            let trouble = format!("“{name}” is not saved: {error}");
            world.resource_mut::<Trouble>().0 = Some(trouble);
        }
    }
}

fn clear_quicksaves(world: &mut World) {
    let Some(places) = world.resource::<Flights>().0.clone() else {
        return;
    };
    let result = logbook::clear_quicksaves(places.flights());
    world.resource_mut::<Trouble>().0 = result.err().map(|error| error.to_string());
    take_stock(world);
}

// ANCHOR: window
/// Changes the window when somebody changes the settings.
fn change_window(
    choices: Res<Choices>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
) {
    let settings = &choices.now.window;
    let mode = window_mode(settings);
    if window.mode != mode {
        window.mode = mode;
    }
    let presentation = presentation(settings);
    if window.present_mode != presentation {
        window.present_mode = presentation;
    }
}

/// How the window fills the screen, if it does.
pub(crate) fn window_mode(settings: &orbiter_core::settings::Window) -> WindowMode {
    if settings.full_screen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    }
}

/// Whether pictures wait for the screen.
pub(crate) fn presentation(settings: &orbiter_core::settings::Window) -> PresentMode {
    if settings.vsync {
        PresentMode::AutoVsync
    } else {
        PresentMode::AutoNoVsync
    }
}
// ANCHOR_END: window

pub(crate) fn plugin(app: &mut App) {
    let is_open = in_state(Stage::Launchpad).or_else(in_state(Stage::Loading));
    app.add_plugins(EguiPlugin::default())
        .init_resource::<Launchpad>()
        .add_systems(PreStartup, spawn_glass)
        .add_systems(OnEnter(Stage::Launchpad), take_stock)
        .add_systems(OnExit(Stage::Launchpad), write_choices)
        .add_systems(EguiPrimaryContextPass, draw.run_if(is_open))
        .add_systems(
            Update,
            (
                switch_glass,
                mark_doubtful,
                take_dropped.run_if(in_state(Stage::Launchpad)),
                change_window.run_if(resource_changed::<Choices>),
            ),
        );
}

#[cfg(test)]
mod tests {
    use std::{env, fs, process};

    use orbiter_core::settings::Settings;

    use super::*;
    use crate::places::Places;

    #[test]
    fn the_reason_stays_until_somebody_chooses_again() {
        AsyncComputeTaskPool::get_or_init(default);
        let home = env::temp_dir().join(format!("orbiter-reason-{}", process::id()));
        fs::create_dir_all(home.join(SCENARIOS)).expect("a folder");
        for name in [LAST, "Broken"] {
            let path = home.join(SCENARIOS).join(format!("{name}.scn"));
            fs::write(path, "BEGIN_SHIPS\nEND_SHIPS\n").expect("a file");
        }
        let mut world = World::new();
        world.init_resource::<Launchpad>();
        world.insert_resource(Choices::unwritten(Settings::default()));
        world.insert_resource(Flights(Some(Places::below(&home))));
        world.insert_resource(Pictures(Installation::new(&home)));
        let selected = |world: &World| {
            let choice = world.resource::<Launchpad>().shelf.selected.clone();
            choice.map(|choice| choice.name().to_owned())
        };

        // The file with the settings has a mistake.
        let reason = Trouble(Some("Something is wrong.".to_owned()));
        world.insert_resource(reason.clone());
        take_stock(&mut world);
        assert_eq!(*world.resource::<Trouble>(), reason);
        assert_eq!(selected(&world).as_deref(), Some(LAST));

        let broken = Choice::Saved("Broken".to_owned());
        answer(&mut world, Request::Select(broken));
        assert_eq!(world.resource::<Trouble>().0, None);
        // It could not begin, and the Launchpad opens again.
        world.insert_resource(reason.clone());
        take_stock(&mut world);
        assert_eq!(*world.resource::<Trouble>(), reason);
        assert_eq!(selected(&world).as_deref(), Some("Broken"));
        fs::remove_dir_all(home).expect("our own folder");
    }
}
