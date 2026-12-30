//! The simulator: a window with the Launchpad and with the flights that begin there.
//!
//! Port of: Src/Orbiter/Orbiter.cpp
//!
//! This is a library, so that a ship of your own can come with a program of its own: see
//! [`Simulator`]. The program of this project is in `main.rs`. It runs with
//! `cargo run --release`, and with `-- --help` it shows its options.

mod choices;
mod control;
mod desk;
mod extensions;
mod films;
mod first_light;
mod gauge;
mod headless;
mod joystick;
mod launchpad;
mod logbook;
#[cfg(feature = "screenshots")]
mod offscreen;
mod options;
mod orrery;
mod panel;
mod pictures;
mod places;
mod questions;
mod scripts;
mod sounds;
mod stage;
mod work;

use std::error::Error;
use std::path::{Path, PathBuf};

use bevy::gilrs::GilrsPlugin;
use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::{WgpuFeatures, WgpuSettings};
use bevy::window::WindowResolution;
pub use bevy_egui::egui;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::files::Installation;
use orbiter_core::settings::Settings;
use orbiter_script::scripts::Scripts;
use orbiter_script::{Cage, ScriptPlugin};
use orbiter_sim::SimulationPlugin;
use orbiter_sim::loading::{LoadError, Loaded};
use orbiter_view::input::Keymap;
use orbiter_view::{ViewPlugin, camera};

use crate::choices::Choices;
pub use crate::extensions::AddWindow;
use crate::extensions::OwnFolders;
use crate::logbook::Choice;
use crate::options::{Errand, HELP, Options, Start};
use crate::places::Places;
use crate::stage::{Flights, Ready, Stage, Trouble};

// ANCHOR: simulator
/// The program before it starts. Whoever has written a ship starts it with this ship.
#[derive(Clone, Debug, Default)]
pub struct Simulator {
    plugins: Vec<fn(&mut App)>,
    folders: Vec<PathBuf>,
}

impl Simulator {
    /// The same with a plugin. When it is added, everything that belongs to the program is
    /// there already.
    #[must_use]
    pub fn with(mut self, plugin: fn(&mut App)) -> Self {
        self.plugins.push(plugin);
        self
    }

    /// The same with a folder of files, which are used before all others.
    #[must_use]
    pub fn with_add_on(mut self, folder: impl Into<PathBuf>) -> Self {
        self.folders.push(folder.into());
        self
    }

    /// Does what the command line says.
    pub fn run(self) -> AppExit {
        let options = match Options::parse(std::env::args_os().skip(1)) {
            Ok(options) => options,
            Err(mistake) => {
                eprintln!("{mistake}. `--help` shows all options.");
                return AppExit::error();
            }
        };
        self.obey(options).unwrap_or_else(|error| {
            eprintln!("{error}");
            AppExit::error()
        })
    }
}
// ANCHOR_END: simulator

impl Simulator {
    /// C++: `WinMain`.
    fn obey(mut self, options: Options) -> Result<AppExit, Box<dyn Error>> {
        let mut app = App::new();
        app.add_plugins(LogPlugin {
            level: options.log.unwrap_or(bevy::log::Level::INFO),
            // On a Mac the first complains at every start about something that nobody can
            // change. The second one says for every picture of a video where it is.
            filter: format!(
                "{},bevy_egui=error,bevy_render::view::window::screenshot=warn",
                bevy::log::DEFAULT_FILTER
            ),
            ..default()
        });
        let places = Places::of_this_computer().unwrap_or_else(|| Places::below("."));
        let mut trouble = None;
        let choices = Choices::read(&places, &options).unwrap_or_else(|error| {
            // Somebody has made a mistake in the file, and wants to correct it.
            trouble = Some(error.to_string());
            let mut choices = Choices::unwritten(Settings::default());
            choices.obey(&options);
            choices
        });

        let settings = &choices.now;
        let own = settings.folders.data.as_deref();
        let searched = places::candidates(options.data.as_deref(), own);
        let data = searched.iter().find(|folder| places::has_files(folder));
        let data = data.cloned();
        let keymap = keymap(data.as_ref(), &places);
        self.folders.extend(options.add_ons);
        match options.errand {
            Some(Errand::Help) => print!("{HELP}"),
            Some(Errand::Keys) => print!("{keymap}"),
            Some(Errand::Settings) => print!("{}", settings.complete()),
            Some(Errand::Version) => {
                println!("orbiter-rs {}", env!("CARGO_PKG_VERSION"))
            }
            Some(Errand::Headless) => {
                app.add_plugins(SimulationPlugin { start: MJD_J2000 })
                    .add_plugins(ScriptPlugin::default());
                self.extend(&mut app, places, choices);
                let start = options.start.unwrap_or_default();
                let world = app.world_mut();
                let loaded = load(world, &data.ok_or(NO_FILES)?, &start)?.0;
                headless::fly(world, loaded, &start, &options.limits)?;
            }
            None => {
                if options.start.is_some() && data.is_none() {
                    return Err(NO_FILES.into());
                }
                #[cfg(feature = "screenshots")]
                if offscreen::is_wanted() {
                    app.add_plugins(offscreen::bevy(window(settings)));
                } else {
                    app.add_plugins(window(settings));
                }
                #[cfg(not(feature = "screenshots"))]
                app.add_plugins(window(settings));
                app.add_plugins(program);
                self.extend(&mut app, places, choices);
                let world = app.world_mut();
                world.insert_resource(keymap);
                world.insert_resource(options.limits);
                world.insert_resource(Trouble(trouble));
                match &data {
                    Some(folder) => launchpad::open_folder(world, folder),
                    None => launchpad::miss_folders(world, searched),
                }
                // A flight on the command line begins without the Launchpad.
                if let Some((start, folder)) = options.start.zip(data) {
                    let (loaded, name) = load(world, &folder, &start)?;
                    world.insert_resource(Ready {
                        loaded,
                        name,
                        start,
                    });
                    app.insert_state(Stage::Loading);
                }
                return Ok(app.run());
            }
        }
        Ok(AppExit::Success)
    }

    // ANCHOR: extend
    /// Adds what the pilot has chosen, and the plugins.
    fn extend(self, app: &mut App, places: Places, choices: Choices) {
        let cage = Cage {
            own: Some(places.scripts()),
            ..default()
        };
        app.insert_resource(OwnFolders(self.folders))
            .insert_resource(Scripts(cage))
            .insert_resource(Flights(Some(places)))
            .insert_resource(choices);
        for plugin in self.plugins {
            // For Bevy, all functions of this kind have the same name, and it does not
            // allow two plugins with one name.
            plugin(app);
        }
    }
    // ANCHOR_END: extend
}

// ANCHOR: program
/// Everything except Bevy itself.
fn program(app: &mut App) {
    app.add_plugins(SimulationPlugin { start: MJD_J2000 })
        .add_plugins(ScriptPlugin::default())
        .add_plugins((ViewPlugin, camera::plugin))
        .add_plugins((
            (stage::plugin, gauge::plugin),
            control::plugin,
            (desk::plugin, questions::plugin),
            films::plugin,
            pictures::plugin,
            sounds::plugin,
            panel::plugin,
            joystick::plugin,
            scripts::plugin,
            launchpad::plugin,
            first_light::plugin,
        ));
    #[cfg(feature = "screenshots")]
    if offscreen::is_wanted() {
        app.add_plugins(offscreen::plugin);
    }
}
// ANCHOR_END: program

/// What a flight on the command line needs, and the Launchpad does not.
const NO_FILES: &str = "\
There are no files of the original Orbiter. `--data FOLDER` says where they are, and the
User Manual explains in Chapter 2 how to get them.";

// ANCHOR: load
/// Reads the scenario of the command line, or the solar system without ships.
fn load(
    world: &World,
    folder: &Path,
    start: &Start,
) -> Result<(Loaded, String), LoadError> {
    let orbiter = extensions::installation(world, folder);
    let flights = world.resource::<Flights>().installation();
    let settings = &world.resource::<Choices>().now;
    let choice = Choice::named(start.scenario.as_deref(), &orbiter, flights.as_ref());
    let file = choice.read(&orbiter, flights.as_ref())?;
    let mut loaded = stage::load(&orbiter, flights.as_ref(), file, settings)?;
    loaded.scenario.date = start.date.or(loaded.scenario.date);
    Ok((loaded, choice.name().to_owned()))
}
// ANCHOR_END: load

/// The keys of the original, changed by a file `keymap.cfg` of an installation, and by the
/// pilot's own one.
fn keymap(data: Option<&PathBuf>, places: &Places) -> Keymap {
    let mut keymap = Keymap::default();
    let folders = data.map(Installation::new).into_iter();
    for folder in folders.chain([places.keys()]) {
        if let Ok(file) = folder.read("keymap.cfg") {
            keymap.read(&file.text);
        }
    }
    keymap
}

/// Bevy with a window of ours.
fn window(settings: &Settings) -> impl PluginGroup {
    let settings = &settings.window;
    let window = Window {
        title: "orbiter-rs".to_owned(),
        resolution: WindowResolution::new(settings.width, settings.height),
        mode: launchpad::window_mode(settings),
        present_mode: launchpad::presentation(settings),
        ..default()
    };
    DefaultPlugins
        .build()
        .disable::<LogPlugin>()
        // See `joystick`.
        .disable::<GilrsPlugin>()
        .set(WindowPlugin {
            primary_window: Some(window),
            ..default()
        })
        .set(renderer())
}

// ANCHOR: renderer
/// Bevy's renderer without wgpu's experimental features.
///
/// By default Bevy asks for everything that the graphics driver lists. Mesa's software
/// driver, which virtual machines use, lists cooperative matrices, a feature for machine
/// learning, and then refuses to start with them (Mesa 26.2, wgpu 30).
fn renderer() -> RenderPlugin {
    RenderPlugin {
        render_creation: WgpuSettings {
            disabled_features: Some(WgpuFeatures::all_experimental_mask()),
            ..default()
        }
        .into(),
        ..default()
    }
}
// ANCHOR_END: renderer

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::{env, fs, process, thread};

    use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};
    use bevy::time::TimeUpdateStrategy;
    use bevy::winit::WinitPlugin;
    use orbiter_core::settings::{Folders, Sound as Volumes};
    use orbiter_core::sound::Sound;
    use orbiter_sim::SimStep;
    use orbiter_sim::pilot::Focus;
    use orbiter_view::air::Skies;
    use orbiter_view::camera::Observer;
    use orbiter_view::sound::{Loudspeaker, Score};

    use super::*;

    /// The whole program without a window on the screen, a graphics card and a sound.
    fn invisible(home: &Path) -> App {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let settings = Settings {
            folders: Folders {
                data: Some(data.clone()),
                ..default()
            },
            sound: Volumes {
                enabled: false,
                ..Volumes::default()
            },
            ..Settings::default()
        };
        let nothing = WgpuSettings {
            backends: None,
            ..default()
        };
        let bevy = window(&settings).build().disable::<WinitPlugin>();
        let mut app = App::new();
        app.add_plugins(bevy.set(RenderPlugin {
            render_creation: nothing.into(),
            ..default()
        }))
        .add_plugins(program)
        .insert_resource(Choices::unwritten(settings))
        .insert_resource(Flights(Some(Places::below(home))));
        launchpad::open_folder(app.world_mut(), &data);
        // One picture is 1/60 s later than the one before, however long it takes.
        let step = std::time::Duration::from_secs_f64(1.0 / 60.0);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(step));
        app.finish();
        app.cleanup();
        app
    }

    fn stage(app: &App) -> Stage {
        *app.world().resource::<State<Stage>>().get()
    }

    // ANCHOR: round_trip
    /// From the Launchpad into a flight, and back. The answer is how many entities and how
    /// many files are left.
    fn fly(app: &mut App, choice: &Choice) -> [usize; 3] {
        assert_eq!(stage(app), Stage::Launchpad);
        stage::depart(app.world_mut(), choice.clone());
        while stage(app) != Stage::Flight {
            app.update();
            thread::yield_now();
        }
        // The tables of the air come from another thread, and stay for all flights.
        while app.world().resource::<Skies>().is_empty() {
            app.update();
            thread::yield_now();
        }
        for _ in 0..30 {
            app.update();
        }
        assert!(app.world().resource::<Focus>().0.is_some());
        stage::leave(app.world_mut());
        for _ in 0..10 {
            app.update();
        }
        let world = app.world();
        [
            world.entities().count_spawned() as usize,
            world.resource::<Assets<Mesh>>().len(),
            world.resource::<Assets<Image>>().len(),
        ]
    }

    #[test]
    #[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
    fn twenty_flights_leave_nothing_behind() {
        let home = env::temp_dir().join(format!("orbiter-flights-{}", process::id()));
        let mut app = invisible(&home);
        app.update();
        let flight = Choice::Original("Delta-glider/Docked at ISS".to_owned());
        // Some things are made for the first flight and stay for all others.
        let first = fly(&mut app, &flight);
        for round in 0..20 {
            assert_eq!(fly(&mut app, &flight), first, "after flight {round}");
        }
        // The last one can go on.
        let last = Choice::Saved(logbook::LAST.to_owned());
        fly(&mut app, &last);
        fs::remove_dir_all(home).expect("our own folder");
    }
    // ANCHOR_END: round_trip

    #[test]
    #[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
    fn no_two_systems_race_in_the_whole_program() {
        let home = env::temp_dir().join(format!("orbiter-order-{}", process::id()));
        let mut app = invisible(&home);
        app.edit_schedule(SimStep, |schedule| {
            schedule.set_build_settings(ScheduleBuildSettings {
                ambiguity_detection: LogLevel::Error,
                ..default()
            });
        });
        app.update();
        fly(
            &mut app,
            &Choice::Original("Delta-glider/Docked at ISS".to_owned()),
        );
        fs::remove_dir_all(home).expect("our own folder");
    }

    // ANCHOR: test_sound
    /// The loudness of the second half of a file, and its length in seconds.
    fn measure(path: &Path) -> (f64, f64) {
        let bytes = fs::read(path).expect("a file");
        let samples = bytes[44..].as_chunks::<2>().0;
        let half = samples[samples.len() / 2..].iter();
        let squares = half.map(|&two| f64::from(i16::from_le_bytes(two)).powi(2));
        let mean = squares.sum::<f64>() / (samples.len() / 2) as f64;
        (mean.sqrt() / 32_767.0, samples.len() as f64 / 96_000.0)
    }

    #[test]
    #[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
    fn a_pilot_hears_the_fans_and_a_camera_the_wind() {
        let home = env::temp_dir().join(format!("orbiter-sound-{}", process::id()));
        fs::create_dir_all(&home).expect("a folder");
        let mut app = invisible(&home);
        app.update();
        let flight = Choice::Original("Delta-glider/DG-S ready for takeoff".to_owned());
        stage::depart(app.world_mut(), flight);
        while stage(&app) != Stage::Flight {
            app.update();
            thread::yield_now();
        }
        let hear = |app: &mut App, name: &str| {
            let world = app.world_mut();
            let path = home.join(name);
            // Without a pilot who has switched it off, but into a file.
            world.resource_mut::<Choices>().now.sound.music = 0.0;
            let mut speaker = world.resource_mut::<Loudspeaker>();
            speaker.record(&path).expect("a file");
            for _ in 0..120 {
                app.update();
            }
            let world = app.world_mut();
            let mut speaker = world.resource_mut::<Loudspeaker>();
            speaker.stop_recording().expect("a complete file");
            let score = world.resource::<Score>().lasting.keys();
            let sounds: Vec<_> = score.map(|&(_, sound)| sound).collect();
            (sounds, measure(&path))
        };
        let ship = app.world().resource::<Focus>().0.expect("a ship");
        app.world_mut().resource_mut::<Observer>().sit_down(ship);
        let (inside, (loudness, seconds)) = hear(&mut app, "inside.wav");
        assert!(inside.contains(&Sound::Fans), "{inside:?}");
        assert!((0.005..0.5).contains(&loudness), "{loudness}");
        // 120 pictures of a sixtieth of a second.
        assert!((seconds - 2.0).abs() < 1e-3, "{seconds}");
        app.world_mut().resource_mut::<Observer>().stand_up();
        let (outside, (loudness, _)) = hear(&mut app, "outside.wav");
        assert_eq!(outside, [Sound::LandedWind]);
        assert!((0.002..0.1).contains(&loudness), "{loudness}");
        fs::remove_dir_all(home).expect("our own folder");
    }
    // ANCHOR_END: test_sound
}
