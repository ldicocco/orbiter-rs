//! Every flight of the original, loaded, saved and loaded again.

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::files::{Installation, TextFile};
use orbiter_core::glam::DVec3;
use orbiter_sim::displays::Cockpit;
use orbiter_sim::loading::{Loaded, save};
use orbiter_sim::pilot::Focus;
use orbiter_sim::predictions::Prediction;
use orbiter_sim::ships::Ship;
use orbiter_sim::turning::Attitude;
use orbiter_sim::{Clock, SimulationPlugin, State, advance};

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

/// The date and all ships, sorted by their names. An attitude goes through three angles,
/// and comes back with other last digits.
fn ships(app: &mut App) -> (f64, Vec<(String, State, String)>) {
    let mut ships = app
        .world_mut()
        .query_filtered::<(&Name, &State, &Attitude), With<Ship>>();
    let mut ships: Vec<_> = ships
        .iter(app.world())
        .map(|(name, state, Attitude(turning))| {
            let axes = [DVec3::Y, DVec3::Z].map(|axis| turning.attitude * axis);
            let [up, nose] = axes.map(|axis| (axis * 1e6).round().as_i64vec3());
            let spin = (turning.spin * 1e9).round().as_i64vec3();
            (name.to_string(), *state, format!("{up} {nose} {spin}"))
        })
        .collect();
    ships.sort_by(|a, b| a.0.cmp(&b.0));
    (app.world().resource::<Clock>().date(), ships)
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
        let copy = TextFile { text, ..file };
        let mut again = world(orbiter, copy);
        assert_eq!(ships(&mut app), ships(&mut again), "{path}");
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
