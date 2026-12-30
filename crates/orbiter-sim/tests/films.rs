//! Recorded flights: those of the original, and one of our own.
//!
//! New: the recordings of the original are its data, not its code.

use std::fs;
use std::path::Path;

use bevy::prelude::*;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::files::{Installation, TextFile};
use orbiter_core::recording::{Event, Recording};
use orbiter_sim::ground::Landed;
use orbiter_sim::loading::{Loaded, VesselClass};
use orbiter_sim::orders::{Order, obey};
use orbiter_sim::pilot::Focus;
use orbiter_sim::playback::{Film, Playing, is_playing};
use orbiter_sim::ships::Ship;
use orbiter_sim::{Clock, SimulationPlugin, State, advance, recorder, session};

fn installation() -> Installation {
    Installation::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data"))
}

/// A world with this flight in it.
fn begin(loaded: Loaded) -> App {
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 });
    session::begin(app.world_mut(), loaded, 0.0);
    app
}

fn ship(world: &mut World, name: &str) -> Entity {
    let mut ships = world.query_filtered::<(Entity, &Name), With<Ship>>();
    let mut ships = ships.iter(world);
    let ship = ships.find(|(_, other)| other.as_str() == name);
    ship.expect("a ship with this name").0
}

/// How far two ships are apart, in meters.
fn between(world: &World, one: Entity, other: Entity) -> f64 {
    let [one, other] = [one, other].map(|ship| world.get::<State>(ship).unwrap());
    one.position.distance(other.position)
}

// ANCHOR: moon
/// The longest recording: from Cape Canaveral to the Moon in three and a half days.
#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn a_glider_flies_to_the_moon_again() {
    let loaded =
        Loaded::read(&installation(), "Scenarios/Tutorials/DG to the moon.scn");
    let mut app = begin(loaded.expect("a scenario with a recording"));
    let world = app.world_mut();
    let glider = world.resource::<Focus>().0.expect("a ship with a pilot");
    assert!(is_playing(world, glider));
    let end = world.resource::<Film>().end();
    assert!((3.0..4.0).contains(&(end / 86_400.0)), "{end}");
    while world.contains_resource::<Film>() {
        let warp = world.resource::<Clock>().warp();
        advance(world, 30.0 / warp);
    }
    assert!(!is_playing(world, glider));
    let landed = world.get::<Landed>(glider).expect("a ship on the ground");
    // Brighton Beach is at 33.44 degrees west and 41.12 degrees north.
    let [longitude, latitude] = landed.spot.position.expect("a place");
    let apart = (longitude + 33.44).hypot(latitude - 41.12);
    assert!(apart < 0.1, "{longitude} {latitude}");
}
// ANCHOR_END: moon

// ANCHOR: walk
/// Somebody who leaves the shuttle during the recording does it again in the film.
#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn an_astronaut_leaves_the_shuttle_again() {
    const FILE: &str = "Scenarios/Space Shuttle Atlantis/Atlantis satellite.scn";
    let orbiter = installation();
    let mut app = begin(Loaded::read(&orbiter, FILE).expect("a scenario"));
    let world = app.world_mut();
    let shuttle = world.resource::<Focus>().0.expect("a ship with a pilot");
    assert!(recorder::start(world).expect("a scenario"));
    let run = |world: &mut World, seconds: f64| {
        for _ in 0..(seconds / 0.1) as u32 {
            advance(world, 0.1);
        }
    };
    run(world, 5.0);
    obey(world, shuttle, Order::Walk);
    run(world, 25.0);
    let (scenario, recording) = recorder::stop(world).expect("a recording");
    let mut men = world.query_filtered::<(Entity, &Name, &VesselClass), With<Ship>>();
    let men = men
        .iter(world)
        .filter(|(.., class)| class.0.contains("MMU"));
    let men: Vec<_> = men.map(|(man, name, _)| (man, name.to_string())).collect();
    let [(man, name)] = &men[..] else {
        panic!("{men:?}");
    };
    let distance = between(world, shuttle, *man);
    let shuttle_name = world.get::<Name>(shuttle).expect("a name").to_string();

    // Through the files, as if somebody else had made it.
    let folder = std::env::temp_dir().join(format!("films-{}", std::process::id()));
    fs::create_dir_all(folder.join("Flights/Walk")).expect("a folder");
    recording
        .write(&folder.join("Flights/Walk"))
        .expect("the files of a recording");
    let read = Recording::read(&Installation::new(&folder), "Walk");
    fs::remove_dir_all(&folder).expect("our own folder");
    let read = read.expect("the same recording");
    let is_born = |(_, event): &&(f64, Event)| matches!(event, Event::Born(_));
    assert_eq!(read.tracks[name].events.iter().filter(is_born).count(), 1);

    let file = TextFile {
        path: "Walk.scn".into(),
        text: scenario,
    };
    let mut loaded = Loaded::from_file(&orbiter, file).expect("our own scenario");
    loaded.film = Some(read);
    let mut app = begin(loaded);
    let world = app.world_mut();
    // Another frame rate than that of the recording.
    let count = |world: &mut World| world.query::<&Playing>().iter(world).count();
    let before = count(world);
    for _ in 0..200 {
        advance(world, 0.15);
    }
    assert_eq!(count(world), before + 1);
    let (shuttle, man) = (ship(world, &shuttle_name), ship(world, name));
    let again = between(world, shuttle, man);
    assert!(
        (again - distance).abs() < 0.1,
        "{again} m, not {distance} m"
    );
}
// ANCHOR_END: walk
