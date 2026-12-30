//! Scripts of the original, as they are.
//!
//! New: the original runs them in its window.

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::ships;
use orbiter_core::vessel::Design;
use orbiter_script::{Cage, Script, ScriptPlugin};
use orbiter_sim::air::Nearby;
use orbiter_sim::air_pilot::{AirPilot, Goal};
use orbiter_sim::loading::Loaded;
use orbiter_sim::modules::Programs;
use orbiter_sim::pilot::{Control, Focus, Lever, Pilot};
use orbiter_sim::{SimulationPlugin, advance_frame, session};

fn data() -> Installation {
    Installation::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data"))
}

/// A flight with its script.
fn flight(scenario: &str, own: Option<&Path>) -> App {
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 });
    let cage = Cage {
        orbiter: Some(data()),
        own: own.map(Into::into),
    };
    app.add_plugins(ScriptPlugin { cage });
    let orbiter = app.world().resource::<Programs>().install(data());
    let loaded = Loaded::read(&orbiter, &format!("Scenarios/{scenario}.scn"));
    let loaded = loaded.unwrap_or_else(|error| panic!("{scenario}: {error}"));
    session::begin(app.world_mut(), loaded, MJD_J2000);
    app
}

/// An empty folder for the files of a script. What is in it comes before the installation.
fn own_folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("orbiter-script-{name}"));
    std::fs::remove_dir_all(&folder).ok();
    std::fs::create_dir_all(&folder).expect("a folder");
    folder
}

/// Everything that the scripts have written, with a mark in front of every mistake.
fn lines(app: &mut App) -> Vec<String> {
    let mut scripts = app.world_mut().query::<&Script>();
    let scripts = scripts.iter(app.world()).flat_map(|script| &script.lines);
    let mark = |is_error| if is_error { "! " } else { "" };
    scripts
        .map(|line| format!("{}{}", mark(line.is_error), line.text))
        .collect()
}

/// Flies until the script has ended, but not longer than some seconds.
fn finish(app: &mut App, seconds: u32) -> Vec<String> {
    const FRAMES: u32 = 30;
    for _ in 0..seconds * FRAMES {
        let mut scripts = app.world_mut().query::<&Script>();
        if !scripts.iter(app.world()).any(Script::is_busy) {
            break;
        }
        advance_frame(app.world_mut(), 1.0 / f64::from(FRAMES));
    }
    lines(app)
}

/// Every section of a test has to say that it has passed.
#[track_caller]
fn assert_passes(lines: &[String], script: &str) {
    let text = data().read(script).expect("a script").text;
    let sections = text.lines().filter(|line| line.trim() == "pass()").count();
    let passed = lines
        .iter()
        .filter(|line| line.ends_with("- passed"))
        .count();
    assert!(sections > 10);
    assert_eq!(passed, sections, "{}", lines.join("\n"));
    assert!(!lines.iter().any(|line| line.starts_with("! ")));
}

#[test]
#[ignore = "needs data/, see tools/upstream.py"]
fn the_test_of_the_ship_functions_passes() {
    const NAME: &str = "Script/Tests/VesselApiTest.lua";
    // This test expects a mistake of the original: a script finds the coefficient `mu` of a
    // foot under the name `mu_lng`. Here it has its own name.
    let own = own_folder("ship");
    let test = data().read(NAME).expect("a script").text;
    let test = test.replace("tdp.mu_lng", "tdp.mu");
    std::fs::create_dir_all(own.join("Script/Tests")).expect("a folder");
    std::fs::write(own.join(NAME), test).expect("a file");
    let mut app = flight("Tests/VesselApiTest", Some(&own));
    assert_passes(&finish(&mut app, 60), NAME);
}

#[test]
#[ignore = "needs data/, see tools/upstream.py"]
fn the_test_of_the_general_functions_passes() {
    const NAME: &str = "Script/Tests/GeneralApiTest.lua";
    let own = own_folder("general");
    let mut app = flight("Tests/GeneralApiTest", Some(&own));
    assert_passes(&finish(&mut app, 60), NAME);
}

#[test]
#[ignore = "needs data/, see tools/upstream.py"]
fn all_others_run_without_a_mistake() {
    for scenario in [
        "Demo/Atlantis Ascent AP",
        "The Solar System/Earth/Earth views 2",
        "Challenges/Challenge 1 - Launch and docking",
        "Challenges/Challenge 2 - Lunar transfer",
        "Challenges/Challenge 3 - Advanced lunar transfer",
        "Challenges/Challenge 4 - Entry and landing",
        "2026 Edition/Solar system",
        "2026 Edition/KSC Update",
        "2026 Edition/Earth views",
        "Navigation/Space Physics/Spin stabilisation",
        "Tutorials/ADI training",
        "Delta-glider/Atmospheric autopilot",
    ] {
        let mut app = flight(scenario, Some(&own_folder("others")));
        let lines = finish(&mut app, 3600);
        let has_failed = lines.iter().any(|line| line.starts_with("! "));
        assert!(!has_failed, "{scenario}: {}", lines.join("\n"));

        println!("{scenario}: {} lines", lines.len());
    }
}

/// The three buttons on the panel start `Script/DG/aap.lua`, and it takes off.
#[test]
#[ignore = "needs data/, see tools/upstream.py"]
fn the_autopilot_on_the_panel_is_a_script_of_the_original() {
    let mut app = flight("Delta-glider/DG-S ready for takeoff", None);
    let world = app.world_mut();
    let ship = world.resource::<Focus>().0.expect("a ship");
    let mut pilot = world.get_mut::<AirPilot>(ship).expect("an autopilot");
    for (goal, value) in [(Goal::Speed, 250.0), (Goal::Altitude, 3000.0)] {
        pilot.set(goal, value);
        pilot.switch(goal);
    }
    let around = |app: &App| {
        let Nearby(around) = app.world().get::<Nearby>(ship).expect("a ground");
        around.expect("a ground")
    };
    assert!(around(&app).altitude < 100.0);
    for _ in 0..300 * 30 {
        advance_frame(app.world_mut(), 1.0 / 30.0);
    }
    let now = around(&app);
    println!("{} m, {} m/s", now.altitude, now.stream.velocity.length());
    assert!((now.altitude - 3000.0).abs() < 10.0);
    assert!((now.stream.velocity.length() - 250.0).abs() < 1.0);

    // Off again: the rudders go back to the middle, and the jobs end.
    let world = app.world_mut();
    let mut pilot = world.get_mut::<AirPilot>(ship).expect("an autopilot");
    for goal in [Goal::Speed, Goal::Altitude] {
        pilot.switch(goal);
    }
    // One line in each step.
    for _ in 0..2 {
        advance_frame(world, 1.0 / 30.0);
    }
    let written = lines(&mut app);
    let last = written.last().map_or("", String::as_str);
    assert!(last.ends_with("(0 jobs left)"), "{written:?}");
    // And without the ship there is no script any more.
    app.world_mut().despawn(ship);
    app.world_mut().flush();
    assert!(lines(&mut app).is_empty());
}

/// An engine of a design, as something that can be compared.
fn engine(design: &Design, number: usize) -> [DVec3; 2] {
    let engine = &design.thrusters[number].engine;
    [engine.place, engine.direction * engine.exhaust_speed]
}

/// The original has the same ship twice: the Shuttle-PB in C++, and ScriptPB in Lua.
#[test]
#[ignore = "needs data/, see tools/upstream.py"]
fn the_ship_in_lua_is_the_ship_in_rust() {
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 });
    app.add_plugins(ScriptPlugin::reading(data()));
    let orbiter = app.world().resource::<Programs>().install(data());
    let lua = Design::read(&orbiter, "ScriptPB");
    let lua = lua.unwrap_or_else(|error| panic!("{error}"));
    let rust = ships::shuttle_pb();

    assert_eq!(lua.size, rust.size);
    assert_eq!(lua.empty_mass, rust.empty_mass);
    assert_eq!(lua.inertia, rust.inertia);
    assert_eq!(lua.tanks, rust.tanks);
    assert_eq!(lua.ports, rust.ports);
    assert_eq!(lua.meshes, rust.meshes);
    assert_eq!(lua.camera, rust.camera);
    // The one in Rust also has points at its nose, at its wings and at its fins.
    let feet = |design: &Design| -> Vec<_> {
        design.gear.feet().iter().map(|foot| foot.place).collect()
    };
    assert!(feet(&rust).starts_with(&feet(&lua)));
    assert_eq!(lua.airframe.cross_sections, rust.airframe.cross_sections);
    // Somebody has changed the elevator of the one in C++ since then.
    let surfaces = |design: &Design| -> Vec<_> {
        let surfaces = design.airframe.surfaces.iter();
        surfaces
            .map(|it| (it.control, it.area, it.place, it.axis, it.animation))
            .collect()
    };
    assert_eq!(surfaces(&lua), surfaces(&rust));
    // `PI` has 15 digits in Lua, so the angles differ behind them.
    assert_eq!(lua.animations.list, rust.animations.list);
    let groups = |design: &Design| -> Vec<_> {
        let parts = design.animations.parts.iter();
        parts
            .map(|part| (part.animation, part.groups.clone()))
            .collect()
    };
    assert_eq!(groups(&lua), groups(&rust));
    // The engines have another order, and so the groups have other numbers.
    for (group, members) in &rust.groups {
        let (_, own) = lua.groups.iter().find(|(other, _)| other == group).unwrap();
        let [lua, rust] = [(&lua, own), (&rust, members)].map(|(design, members)| {
            let members = members.iter().map(|&it| engine(design, it));
            members.collect::<Vec<_>>()
        });
        assert_eq!(lua, rust, "{group}");
    }
    // The functions of the wings were asked in a wind tunnel, the tables were typed. The
    // drag of the first wing has other numbers in C++.
    let wings = lua.airframe.airfoils.iter().zip(&rust.airframe.airfoils);
    for ((lua, rust), has_same_drag) in wings.zip([false, true]) {
        assert_eq!([lua.chord, lua.area], [rust.chord, rust.area]);
        // At 180 degrees the tunnel measures a tiny angle before the end.
        for degrees in -179..180 {
            let angle = f64::from(degrees).to_radians();
            let [lua, rust] = [lua, rust].map(|wing| wing.profile.at(angle, 0.5));
            assert!((lua.lift - rust.lift).abs() < 1e-9, "{degrees}");
            let gap = (lua.drag - rust.drag).abs();
            assert!(!has_same_drag || gap < 1e-3, "{degrees}: {gap}");
        }
    }
}

#[test]
#[ignore = "needs data/, see tools/upstream.py"]
fn a_ship_from_a_script_flies_like_every_other_one() {
    /// Here a Shuttle-PB stands on the ground.
    const SCENARIO: &str = "Scenarios/Demo/The 1999 solar eclipse.scn";
    let heights = ["ShuttlePB", "ScriptPB"].map(|class| {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { start: MJD_J2000 });
        app.add_plugins(ScriptPlugin::reading(data()));
        let orbiter = app.world().resource::<Programs>().install(data());
        let mut loaded = Loaded::read(&orbiter, SCENARIO).expect("a scenario");
        let mut ships = loaded.scenario.ships.iter_mut();
        let ship = ships.find(|ship| ship.class == "ShuttlePB");
        let ship = ship.expect("a Shuttle-PB");
        class.clone_into(&mut ship.class);
        let name = ship.name.clone();
        session::begin(app.world_mut(), loaded, MJD_J2000);
        let mut ships = app
            .world_mut()
            .query_filtered::<(Entity, &Name), With<Pilot>>();
        let ship = ships
            .iter(app.world())
            .find(|(_, own)| own.as_str() == name);
        let (ship, _) = ship.expect("the ship");
        for _ in 0..300 {
            let mut pilot = app.world_mut().get_mut::<Pilot>(ship).expect("a pilot");
            pilot.hold(Control::Raise(Lever::Hover), 1.0);
            advance_frame(app.world_mut(), 1.0 / 30.0);
        }
        let nearby = app.world().get::<Nearby>(ship).expect("a ground");
        nearby.0.as_ref().expect("a ground").altitude
    });
    assert!(heights[0] > 20.0);
    assert!((heights[0] - heights[1]).abs() < 1e-6, "{heights:?}");
}
