//! Ships whose program is a script.
//!
//! New: the original has no tests.

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use orbiter_core::constants::MJD_J2000;
use orbiter_core::files::Installation;
use orbiter_core::scenario::Notes;
use orbiter_core::surroundings::Surroundings;
use orbiter_core::vessel::Group;
use orbiter_script::helm;
use orbiter_script::requests::{Keyboard, Request, Requests};
use orbiter_script::scripts::{self, Script, ScriptPlugin};
use orbiter_sim::air::Nearby;
use orbiter_sim::loading::{self, Loaded};
use orbiter_sim::modules::Programs;
use orbiter_sim::pilot::{Control, Focus, Pilot, SmallThrusters};
use orbiter_sim::trial::Trial;
use orbiter_sim::vessels::Hull;
use orbiter_sim::{Clock, SimulationPlugin, advance_frame, session};

fn data() -> Installation {
    Installation::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data"))
}

/// The Quadcopter on a landing pad in Florida.
fn quadcopter() -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 });
    app.add_plugins(ScriptPlugin::reading(data()));
    let orbiter = app.world().resource::<Programs>().install(data());
    let file = "Scenarios/Quadcopter/Quadcopter at KSC.scn";
    let loaded = Loaded::read(&orbiter, file).expect("a scenario");
    session::begin(app.world_mut(), loaded, MJD_J2000);
    let ship = app.world().resource::<Focus>().0.expect("a ship");
    (app, ship)
}

/// Lets some seconds of real time pass, while the hands do something.
fn fly(app: &mut App, ship: Entity, seconds: f64, hands: &[(Control, f64)]) {
    const FRAMES: f64 = 30.0;
    for _ in 0..(seconds * FRAMES) as usize {
        let mut pilot = app.world_mut().get_mut::<Pilot>(ship).expect("a pilot");
        for &(control, strength) in hands {
            pilot.hold(control, strength);
        }
        advance_frame(app.world_mut(), 1.0 / FRAMES);
    }
}

/// Where the ship is, and how it moves.
fn around(app: &App, ship: Entity) -> Surroundings {
    let nearby = app.world().get::<Nearby>(ship).expect("a ship");
    nearby.0.expect("a ground")
}

/// Types a line into a terminal, and gives everything that is written there.
fn say(app: &mut App, terminal: Entity, line: &str) -> Vec<String> {
    let mut script = app.world_mut().get_mut::<Script>(terminal).expect("it");
    script.enter(line);
    scripts::answer(app.world_mut());
    let script = app.world().get::<Script>(terminal).expect("it");
    script.lines.iter().map(|line| line.text.clone()).collect()
}

/// The angle between two courses, whatever way round.
fn gap(one: f64, other: f64) -> f64 {
    let gap = one - other;
    gap.sin().atan2(gap.cos()).abs()
}

#[test]
#[ignore = "needs data/, see tools/upstream.py"]
fn the_quadcopter_obeys_a_pilot() {
    let (mut app, ship) = quadcopter();
    let start = around(&app, ship);
    fly(&mut app, ship, 5.0, &[]);
    let rest = around(&app, ship);
    assert!((rest.altitude - start.altitude).abs() < 0.01, "{rest:?}");

    // The lever says how fast it climbs: from 5 m/s down to 5 m/s up.
    fly(&mut app, ship, 10.0, &[(Control::Throttle, 0.9)]);
    let up = around(&app, ship);
    assert!((up.velocity.y - 4.0).abs() < 0.02, "{up:?}");
    fly(&mut app, ship, 10.0, &[(Control::Throttle, 0.5)]);
    let high = around(&app, ship);
    assert!(high.velocity.length() < 0.3, "{high:?}");
    // Ten seconds with 4 m/s, less the time in which it gets faster. How high the pad itself
    // is depends on the maps that somebody has.
    let climb = high.altitude - start.altitude;
    assert!((35.0..40.0).contains(&climb), "{climb}");

    // Half of the stick is half of 45 degrees. The nose goes down, and it flies ahead.
    let ahead = Control::Fire(Group::PitchDown);
    fly(&mut app, ship, 10.0, &[(ahead, 0.5)]);
    let fast = around(&app, ship);
    assert!((fast.angles.pitch.to_degrees() + 22.5).abs() < 0.1);
    let course = fast.velocity.x.atan2(fast.velocity.z);
    assert!(gap(course, fast.angles.heading) < 0.1, "{fast:?}");
    assert!(fast.velocity.length() > 5.0, "{fast:?}");
    assert!((fast.altitude - high.altitude).abs() < 0.1, "{fast:?}");
}

#[test]
#[ignore = "needs data/, see tools/upstream.py"]
fn the_quadcopter_obeys_a_script() {
    let (mut app, ship) = quadcopter();
    let terminal = scripts::open(app.world_mut(), "terminal");
    say(&mut app, terminal, "v = vessel.get_interface('QC-01')");
    say(&mut app, terminal, "v:set_alt(50); v:set_course(90, 10)");
    say(&mut app, terminal, "v:set_autoheading(true)");
    fly(&mut app, ship, 60.0, &[]);
    let it = around(&app, ship);
    let height = it.altitude - it.ground.elevation;
    println!("{it:?} {height}");
    assert!((height - 50.0).abs() < 0.5, "{height}");
    assert!((it.velocity.x - 10.0).abs() < 0.1, "{it:?}");
    assert!(it.velocity.z.abs() < 0.1, "{it:?}");
    assert!(gap(it.angles.heading, 90f64.to_radians()) < 0.02);

    // A frame of the program is a second and more now, but the ship takes short steps.
    app.world_mut().resource_mut::<Clock>().set_warp(100.0, 0.0);
    fly(&mut app, ship, 5.0, &[]);
    let it = around(&app, ship);
    println!("{it:?}");
    assert!((it.velocity.x - 10.0).abs() < 0.1, "{it:?}");
    assert!(it.angles.bank.abs() < 0.2, "{it:?}");

    // Without a word it is the pilot's again.
    let lines = say(
        &mut app,
        terminal,
        "v:set_alt(); v:set_course(); v:fly_home()",
    );
    assert!(lines.last().is_some_and(|line| line.contains("fly_home")));
}

/// Writes the files of a ship that writes down everything that happens to it.
fn diary(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("orbiter-script-{name}"));
    std::fs::remove_dir_all(&folder).ok();
    let class = folder.join("Config/Vessels");
    std::fs::create_dir_all(class.join("Diary")).expect("a folder");
    let write = |file: &str, text: &str| {
        std::fs::write(class.join(file), text).expect("a file");
    };
    write(
        "Diary.cfg",
        "Module = ScriptVessel\nScript = Diary/Diary.lua\nCrew = 3\n",
    );
    write("Diary/pages.lua", "return {book = {}}\n");
    write("Diary/Diary.lua", include_str!("diary.lua"));
    folder
}

fn scripts(app: &mut App) {
    app.add_plugins(ScriptPlugin::default());
}

/// What the ship has written down until now.
fn read(trial: &mut Trial) -> Vec<String> {
    let terminal = scripts::open(trial.app.world_mut(), "reader");
    let ask = "term.out(vessel.get_interface('Diary'):read())";
    let lines = say(&mut trial.app, terminal, ask);
    trial.app.world_mut().despawn(terminal);
    lines[1].split(", ").map(str::to_owned).collect()
}

#[test]
fn a_script_describes_a_ship_and_hears_what_happens() {
    let folder = diary("hears");
    let folder = folder.to_str().expect("a name");
    let mut trial = Trial::new(scripts, folder, "Diary", Notes::default())
        .unwrap_or_else(|error| panic!("{error}"));
    // The class file says that there are three people, and each of them has 100 kg.
    assert_eq!(trial.part::<Hull>().empty_mass, 1300.0);
    trial.fly(2, 0.5);
    let ship = trial.ship;
    let world = trial.app.world_mut();
    world.resource_mut::<Focus>().0 = Some(ship);
    world.entity_mut(ship).insert(SmallThrusters::Move);
    trial.fly(1, 0.5);
    let heard = read(&mut trial);
    let expected = [
        "caps 3",
        "load 0",
        "created",
        "step 0.0",
        "step 0.5",
        "focus true",
        "rcs 2",
        "step 1.0",
    ];
    assert_eq!(heard, expected);
}

#[test]
fn a_ship_with_a_script_can_be_saved() {
    let folder = diary("saves");
    let folder = folder.to_str().expect("a name");
    let mut notes = Notes::default();
    notes.set("PAGES", "7 of 100");
    let mut trial = Trial::new(scripts, folder, "Diary", notes)
        .unwrap_or_else(|error| panic!("{error}"));
    trial.fly(3, 0.5);
    let saved = loading::save(trial.app.world_mut()).expect("a text");
    // One page more for every step.
    assert!(saved.contains("PAGES 10 of 100"), "{saved}");
    // A script can ask everything meanwhile.
    assert!(saved.contains("TIME 1"), "{saved}");
    // Nothing can change while somebody writes, not even by a script.
    let [line] = trial.part::<Script>().lines.as_slice() else {
        panic!("one line");
    };
    let problem = "v.set_emptymass: nothing can change while a flight is saved";
    assert!(line.text.ends_with(problem), "{line:?}");
}

#[test]
fn a_function_that_fails_is_not_called_again() {
    let folder = diary("fails");
    let folder = folder.to_str().expect("a name");
    let mut trial = Trial::new(scripts, folder, "Diary", Notes::default())
        .unwrap_or_else(|error| panic!("{error}"));
    let terminal = scripts::open(trial.app.world_mut(), "terminal");
    let line = "vessel.get_interface('Diary'):tear()";
    say(&mut trial.app, terminal, line);
    trial.fly(3, 0.5);
    let requests = trial.app.world_mut().resource_mut::<Requests>().take();
    let [Request::Notice(problem)] = requests.as_slice() else {
        panic!("{requests:?}");
    };
    assert!(problem.contains("Diary.lua:"), "{problem}");
    assert!(problem.contains("no page"), "{problem}");
    assert!(!read(&mut trial).iter().any(|line| line.starts_with("step")));
}

#[test]
fn a_script_can_keep_a_key_for_itself() {
    let folder = diary("keys");
    let folder = folder.to_str().expect("a name");
    let mut trial = Trial::new(scripts, folder, "Diary", Notes::default())
        .unwrap_or_else(|error| panic!("{error}"));
    let ship = trial.ship;
    let world = trial.app.world_mut();
    world.resource_mut::<Focus>().0 = Some(ship);
    let [a, g, k] = ["A", "G", "K"].map(|name| Keyboard::key(name).expect("a key"));
    *world.resource_mut::<Keyboard>() = Keyboard {
        held: [a, g, k].into(),
        pressed: vec![g, a],
        released: Vec::new(),
    };
    let used = helm::offer_keys(world);
    assert_eq!(used.moved, [g].into());
    assert_eq!(used.held, [k].into());
    let heard = read(&mut trial);
    assert!(heard.contains(&"key G true".to_owned()), "{heard:?}");
}

#[test]
fn a_mistake_in_a_script_has_a_line() {
    let folder = diary("mistake");
    let file = folder.join("Config/Vessels/Diary/Diary.lua");
    let text = std::fs::read_to_string(&file).expect("a file");
    let text = text.replace("vi:set_emptymass(", "vi:set_empty_mass(");
    std::fs::write(&file, text).expect("a file");
    let folder = folder.to_str().expect("a name");
    let error = Trial::new(scripts, folder, "Diary", Notes::default());
    let error = error.err().expect("no such function").to_string();
    assert!(error.contains("Diary.lua:"), "{error}");
    assert!(error.contains("set_empty_mass"), "{error}");
}
