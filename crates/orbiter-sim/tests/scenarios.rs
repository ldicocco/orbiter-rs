//! Every flight of the original, loaded, saved and loaded again.

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use orbiter_core::config::Config;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::elements::Orbit;
use orbiter_core::files::{Installation, TextFile};
use orbiter_core::glam::DVec3;
use orbiter_core::scenario::Notes;
use orbiter_sim::ascent::engage;
use orbiter_sim::attachments::AttachedTo;
use orbiter_sim::composites::FliesWith;
use orbiter_sim::displays::Cockpit;
use orbiter_sim::loading::{Loaded, save};
use orbiter_sim::pilot::Focus;
use orbiter_sim::predictions::Prediction;
use orbiter_sim::ships::Ship;
use orbiter_sim::stack::{Shuttle, Stage};
use orbiter_sim::turning::Attitude;
use orbiter_sim::{Clock, SimulationPlugin, State, advance, advance_frame};

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

/// All scenarios, as paths below the folder.
fn scenarios(folder: &Path, below: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut entries: Vec<_> = std::fs::read_dir(folder)
        .expect("a folder")
        .map(|entry| entry.expect("an entry"))
        .collect();
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        let name = format!("{below}/{}", entry.file_name().to_string_lossy());
        if entry.path().is_dir() {
            found.extend(scenarios(&entry.path(), &name));
        } else if name.ends_with(".scn") {
            found.push(name);
        }
    }
    found
}

/// A world with this flight.
fn world(orbiter: &Installation, file: TextFile) -> App {
    let path = file.path.clone();
    let loaded = Loaded::from_file(orbiter, file);
    let loaded = loaded.unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: 0.0 });
    loaded.spawn(app.world_mut(), MJD_J2000);
    app
}

/// A ship, as the test compares it.
#[derive(Debug)]
struct Seen {
    name: String,
    state: State,
    turning: String,
    is_carried: bool,
}

/// An attitude goes through three angles, and comes back with other last digits. So does
/// the place of a ship that is carried, because it follows from the attitude of the ship
/// that carries it. Everything else is the same number.
impl PartialEq for Seen {
    fn eq(&self, other: &Self) -> bool {
        /// In meters, and in meters per second.
        const NEAR: [f64; 2] = [1e-3, 1e-6];
        let way = self.state.position - other.state.position;
        let change = self.state.velocity - other.state.velocity;
        let is_near = way.length() < NEAR[0] && change.length() < NEAR[1];
        self.name == other.name
            && self.turning == other.turning
            && self.is_carried == other.is_carried
            && (self.state == other.state || (self.is_carried && is_near))
    }
}

/// The date and all ships, sorted by their names.
fn ships(app: &mut App) -> (f64, Vec<Seen>) {
    type Carried = Or<(With<FliesWith>, With<AttachedTo>)>;
    let mut ships = app
        .world_mut()
        .query_filtered::<(Entity, &Name, &State, &Attitude), With<Ship>>();
    let mut carried = app.world_mut().query_filtered::<(), Carried>();
    let world = app.world();
    let mut ships: Vec<_> = ships
        .iter(world)
        .map(|(ship, name, &state, Attitude(turning))| {
            let axes = [DVec3::Y, DVec3::Z].map(|axis| turning.attitude * axis);
            let [up, nose] = axes.map(|axis| (axis * 1e6).round().as_i64vec3());
            let spin = (turning.spin * 1e9).round().as_i64vec3();
            Seen {
                name: name.to_string(),
                state,
                turning: format!("{up} {nose} {spin}"),
                is_carried: carried.get(world, ship).is_ok(),
            }
        })
        .collect();
    ships.sort_by(|a, b| a.name.cmp(&b.name));
    (world.resource::<Clock>().date(), ships)
}

/// What a scenario says about the displays.
fn displays(text: &str) -> Vec<(String, Notes)> {
    let config = Config::parse(text);
    let blocks = ["HUD", "MFD"].into_iter().flat_map(|kind| {
        let blocks = config.lists(kind).map(move |(title, lines)| {
            let notes = lines.iter().map(|line| line.entry()).collect();
            (format!("{kind} {title}"), notes)
        });
        blocks.collect::<Vec<_>>()
    });
    blocks.collect()
}

// ANCHOR: every
#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn every_scenario_survives_being_saved() {
    let orbiter = &Installation::new(data());
    let paths = scenarios(&data().join("Scenarios"), "Scenarios");
    assert!(paths.len() > 100);
    let check = |path: &String| {
        let file = orbiter.read(path).expect("a text");
        let mut app = world(orbiter, file.clone());
        for _ in 0..3 {
            advance(app.world_mut(), 0.7);
        }
        let text = save(app.world_mut()).expect("a scenario");
        let copy = TextFile {
            text: text.clone(),
            ..file
        };
        let mut again = world(orbiter, copy);
        assert_eq!(ships(&mut app), ships(&mut again), "{path}");
        // The displays are open as before, so nothing about them has to change.
        let twice = save(again.world_mut()).expect("a scenario");
        assert_eq!(displays(&text), displays(&twice), "{path}");
    };
    std::thread::scope(|scope| {
        for some in paths.chunks(paths.len().div_ceil(4)) {
            scope.spawn(|| some.iter().for_each(check));
        }
    });
}
// ANCHOR_END: every

// ANCHOR: lunar
#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn the_originals_flight_to_the_moon_arrives() {
    let orbiter = &Installation::new(data());
    let path = "Scenarios/Navigation/Lunar transfer/Lunar transfer 2.scn";
    let app = world(orbiter, orbiter.read(path).expect("a text"));
    let world = app.world();
    let ship = world.resource::<Focus>().0.expect("a ship");
    let cockpit = Cockpit { world, ship };
    let mut bodies = cockpit.bodies().into_iter();
    let moon = bodies.find(|body| cockpit.name(*body) == "Moon").unwrap();
    let earth = cockpit.center(ship).unwrap();
    let start = (earth, cockpit.motion(ship, earth).unwrap());
    let now = cockpit.clock().date();
    let mut flight = Prediction::new(world, start, now, None).unwrap();
    let visit = flight.visit(world, moon, now + 10.0).unwrap();
    // Whoever flew this has aimed at the middle of the Moon, and has hit it.
    let lowest = visit.orbit.periapsis_distance();
    assert!(lowest < 100e3, "{lowest}");
    assert!((visit.date - now - 5.0).abs() < 0.1, "{}", visit.date - now);
}
// ANCHOR_END: lunar

// ANCHOR: ascent
#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn the_originals_shuttle_reaches_its_orbit() {
    let orbiter = &Installation::new(data());
    let path = "Scenarios/Demo/Atlantis Ascent AP.scn";
    let file = orbiter.read(path).expect("a text");
    let mut app = world(orbiter, file.clone());
    let pilot = |app: &App| app.world().resource::<Focus>().0.expect("a ship");
    advance(app.world_mut(), 0.1);
    let ship = pilot(&app);
    engage(app.world_mut(), ship);

    // Somebody saves the flight while the boosters burn, and goes on another day.
    fn wait(app: &mut App, seconds: f64) {
        // Ten times faster than time, on a screen with 60 pictures in a second. Ships that
        // part are near each other, which sets the clock back, and the pilot speeds it up.
        for _ in 0..(seconds * 6.0) as usize {
            app.world_mut().resource_mut::<Clock>().set_warp(10.0, 0.0);
            advance_frame(app.world_mut(), 1.0 / 60.0);
        }
    }
    wait(&mut app, 60.0);
    let text = save(app.world_mut()).expect("a scenario");
    let mut app = world(orbiter, TextFile { text, ..file });
    let ship = pilot(&app);
    let stage = |app: &App| app.world().get::<Shuttle>(ship).expect("a shuttle").stage;
    assert_eq!(stage(&app), Stage::Boosters);
    for (seconds, wanted) in [(75.0, Stage::Tank), (400.0, Stage::Orbit)] {
        wait(&mut app, seconds);
        assert_eq!(stage(&app), wanted);
    }
    let orbit = |app: &App| {
        let cockpit = Cockpit {
            world: app.world(),
            ship,
        };
        let earth = cockpit.center(ship).expect("the Earth");
        let motion = cockpit.motion(ship, earth).expect("a state");
        let orbit = Orbit::from_state(motion, cockpit.mu(earth).expect("a mass"));
        let radius = cockpit.radius(earth).expect("a radius");
        let far = orbit.apoapsis_distance().expect("an ellipse");
        [orbit.periapsis_distance(), far].map(|distance| (distance - radius) / 1e3)
    };
    let [_, highest] = orbit(&app);
    assert!((345.0..360.0).contains(&highest), "{highest}");

    // The small engines make it round.
    wait(&mut app, 1500.0);
    let [lowest, highest] = orbit(&app);
    assert!(lowest > 250.0 && highest < 420.0, "{lowest} {highest}");
}
// ANCHOR_END: ascent
