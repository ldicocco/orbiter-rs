//! One flight after another in the same world.

use std::path::Path;

use bevy::prelude::*;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::files::{Installation, TextFile};
use orbiter_core::settings::{Physics, Rules};
use orbiter_golden::winter;
use orbiter_sim::loading::Loaded;
use orbiter_sim::pilot::Focus;
use orbiter_sim::session::{begin, end};
use orbiter_sim::ships::Ship;
use orbiter_sim::turning::Attitude;
use orbiter_sim::{Clock, SimulationPlugin, State, advance};

/// How many entities there are, and how many different combinations of components with
/// something in them.
fn count(world: &World) -> [usize; 2] {
    let archetypes = world.archetypes().iter();
    let used = archetypes.filter(|archetype| !archetype.is_empty());
    [world.entities().count_spawned() as usize, used.count()]
}

/// Where the ships are after a few steps, to the last digit.
fn fly(world: &mut World) -> Vec<(String, State, Attitude)> {
    for _ in 0..20 {
        advance(world, 0.1);
    }
    let mut ships = world.query_filtered::<(&Name, &State, &Attitude), With<Ship>>();
    let ships = ships.iter(world);
    let mut ships: Vec<_> = ships
        .map(|(name, state, attitude)| (name.to_string(), *state, *attitude))
        .collect();
    ships.sort_by(|one, other| one.0.cmp(&other.0));
    ships
}

// ANCHOR: twenty
#[test]
#[ignore = "needs the original's files: tools/upstream.py fetch, then data"]
fn the_same_flight_twenty_times() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let orbiter = Installation::new(data);
    let load = |scenario: &str, rules: &Rules, physics: &Physics| {
        let file = orbiter.read(&format!("Scenarios/{scenario}.scn"));
        let file = file.expect("a scenario");
        Loaded::with_rules(&orbiter, file, rules, physics).expect("a flight")
    };
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 });
    let world = app.world_mut();
    // Whatever Bevy creates when it runs a system for the first time belongs to nobody.
    let usual = (Rules::default(), Physics::default());
    begin(
        world,
        load("Delta-glider/Docked at ISS", &usual.0, &usual.1),
        0.0,
    );
    fly(world);
    end(world);

    let empty = count(world);
    let mut first = None;
    for round in 0..20 {
        begin(
            world,
            load("Delta-glider/Docked at ISS", &usual.0, &usual.1),
            0.0,
        );
        assert!(world.resource::<Focus>().0.is_some());
        let ships = fly(world);
        end(world);
        assert_eq!(count(world), empty, "after flight {round}");
        assert_eq!(world.resource::<Focus>().0, None);
        assert_eq!(*first.get_or_insert_with(|| ships.clone()), ships);
        // Another flight in between, with other rules, leaves nothing behind.
        let rules = Rules {
            damage: true,
            unlimited_fuel: true,
            strict_docking: true,
            ..Rules::default()
        };
        let physics = Physics {
            tides: true,
            uneven_gravity: round % 5 == 0,
            ..Physics::default()
        };
        begin(
            world,
            load("Demo/Atlantis Ascent AP", &rules, &physics),
            0.0,
        );
        world.resource_mut::<Clock>().set_warp(10.0, 0.0);
        fly(world);
        end(world);
        assert_eq!(count(world), empty, "after the shuttle's flight {round}");
    }
}
// ANCHOR_END: twenty

#[test]
fn a_pilot_whose_ship_is_not_there_sits_in_the_first_one() {
    let folder = winter("focus");
    std::fs::create_dir_all(folder.join("Config/Vessels")).expect("a folder");
    let probe = "ClassName = Probe\nMass = 1000\nSize = 5\n";
    std::fs::write(folder.join("Config/Vessels/Probe.cfg"), probe).expect("a file");
    let orbiter = Installation::new(folder);
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 });
    let world = app.world_mut();
    let ship = |name: &str| {
        format!(
            "{name}:Probe\n STATUS Orbiting Earth\n RPOS 7000000 0 0\n \
             RVEL 0 0 7546\nEND\n"
        )
    };
    let ships = ["One", "Two"].map(ship).concat();
    for (focus, expected) in [
        ("", "One"),
        ("BEGIN_FOCUS\n Ship Two\nEND_FOCUS\n", "Two"),
        ("BEGIN_FOCUS\n Ship Three\nEND_FOCUS\n", "One"),
    ] {
        let file = TextFile {
            path: "Scenarios/Focus.scn".into(),
            text: format!(
                "BEGIN_ENVIRONMENT\n System Sol\n Date MJD 61436.9\n\
                 END_ENVIRONMENT\n{focus}BEGIN_SHIPS\n{ships}END_SHIPS\n"
            ),
        };
        let loaded = Loaded::from_file(&orbiter, file);
        begin(world, loaded.unwrap_or_else(|error| panic!("{error}")), 0.0);
        let pilot = world.resource::<Focus>().0.expect("a ship");
        assert_eq!(world.get::<Name>(pilot).expect("a name").as_str(), expected);
    }
}
