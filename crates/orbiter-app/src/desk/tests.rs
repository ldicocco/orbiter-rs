//! Clicks into the windows, without a window.
//!
//! New: the original has no tests for its dialogs.

use bevy::state::app::StatesPlugin;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use orbiter_core::almanac::Almanac;
use orbiter_core::atmosphere::AirSource;
use orbiter_core::camera::TrackMode;
use orbiter_core::constants::{GRAVITATIONAL_CONSTANT, MJD_J2000};
use orbiter_core::dates::{Date, utc_to_tt};
use orbiter_core::elements::Elements;
use orbiter_core::files::Installation;
use orbiter_core::glam::DVec3;
use orbiter_core::gravity::StateVector;
use orbiter_core::recording::{Event, Recording};
use orbiter_core::settings::{Settings, View};
use orbiter_core::ships::glider::delta_glider;
use orbiter_core::system::{
    CelestialBody, EpochElements, OrbitSource, Shape, Spin, System,
};
use orbiter_script::ScriptPlugin;
use orbiter_script::requests::Question;
use orbiter_sim::animations::{AnimationStates, Progress, Switches};
use orbiter_sim::arm::{Arm, Joint};
use orbiter_sim::celestials::{Sky, spawn_system};
use orbiter_sim::docking::Guide;
use orbiter_sim::hud::HeadUp;
use orbiter_sim::pilot::{Control, Focus, Lever};
use orbiter_sim::playback::{self, Film};
use orbiter_sim::ships::{Ship, launch};
use orbiter_sim::vessels::equip;
use orbiter_sim::{Clock, SimulationPlugin, State, advance};
use orbiter_view::camera::{Observer, Tie};
use orbiter_view::lines::Shown;
use orbiter_view::saving::Presets;

use super::*;
use crate::choices::Choices;
use crate::control::{Before, Held, Order};
use crate::extensions::AddWindow;
use crate::gauge::{Gauge, Part};
use crate::panel::Notice;
use crate::places::Places;
use crate::scripts;
use crate::stage::{Current, Flights};

/// A star, a planet and a moon, and two gliders that go around the planet.
fn world() -> (App, [Entity; 2]) {
    let body = |name: &str, mass: f64, circle: Option<(usize, f64)>| CelestialBody {
        name: name.to_owned(),
        parent: circle.map(|(parent, _)| parent),
        mass,
        radius: 1e6,
        orbit: OrbitSource {
            elements: circle.map(|(_, radius)| EpochElements {
                elements: Elements {
                    semi_major_axis: radius,
                    ..default()
                },
                epoch: MJD_J2000,
                parent_equator: false,
            }),
            ..default()
        },
        spin: Spin::default(),
        shape: Shape::default(),
        air: AirSource::default(),
        relief: None,
    };
    let system = System {
        name: "Test".to_owned(),
        bodies: vec![
            body("Star", 2e30, None),
            body("Planet", 5.97e24, Some((0, 1.5e11))),
            body("Moon", 7.3e22, Some((1, 3.8e8))),
        ],
    };
    let almanac = Almanac::read(&Installation::new("nowhere"), &system);
    let almanac = almanac.expect("no body has a theory");
    let mut app = App::new();
    app.add_plugins(SimulationPlugin { start: MJD_J2000 });
    let world = app.world_mut();
    spawn_system(world, &system, almanac);
    let planet = world.resource::<Sky>().entities()[1];
    let ships = [("GL-01", 7e6), ("GL-02", 8e6)].map(|(name, radius)| {
        let state = StateVector {
            position: DVec3::X * radius,
            velocity: DVec3::Z * (GRAVITATIONAL_CONSTANT * 5.97e24 / radius).sqrt(),
        };
        let ship = launch(world, name, planet, state).expect("a planet");
        equip(world, ship, &delta_glider(false));
        ship
    });
    let mut observer = Observer::default();
    observer.sit_down(ships[0]);
    world.insert_resource(observer);
    world.insert_resource(Focus(Some(ships[0])));
    world.insert_resource(Choices::unwritten(Settings::default()));
    world.init_resource::<Before>();
    world.init_resource::<Held>();
    world.init_resource::<Paused>();
    world.init_resource::<Shown>();
    world.init_resource::<Presets>();
    world.init_resource::<Desk>();
    world.init_resource::<Keymap>();
    world.init_resource::<HeadUp>();
    world.init_resource::<bevy::prelude::Time<Real>>();
    world.init_resource::<orbiter_view::camera::CurrentView>();
    (app, ships)
}

/// A screen on which only this window is open.
fn screen(tool: Option<Tool>) -> (Harness<'static, App>, [Entity; 2]) {
    let (mut app, ships) = world();
    let mut desk = app.world_mut().resource_mut::<Desk>();
    if let Some(tool) = tool {
        desk.toggle(tool);
    }
    let show = |ui: &mut Ui, app: &mut App| run(ui.ctx(), app.world_mut());
    let builder = Harness::builder().with_size([1280.0, 800.0]);
    (builder.build_ui_state(show, app), ships)
}

/// Clicks something in a window.
#[track_caller]
fn click(screen: &mut Harness<App>, label: &str) {
    screen.get_by_label(label).click();
    screen.run();
}

// ANCHOR: test_menu
#[test]
fn the_menu_opens_windows() {
    let (mut screen, _) = screen(None);
    assert!(screen.query_by_label("Camera").is_none());
    screen
        .state_mut()
        .world_mut()
        .resource_mut::<Desk>()
        .toggle_menu();
    screen.run();
    click(&mut screen, "Camera");
    screen.get_by_label("Remember this view");
    click(&mut screen, "Time");
    screen.get_by_label("Go there");
    // `Esc` closes what was opened last.
    screen.key_press(egui::Key::Escape);
    screen.run();
    assert!(screen.query_by_label("Go there").is_none());
    screen.get_by_label("Remember this view");
}
// ANCHOR_END: test_menu

#[test]
fn every_window_works_with_and_without_a_ship() {
    let (mut screen, ships) = screen(None);
    let mut desk = screen.state_mut().world_mut().resource_mut::<Desk>();
    let tools: Vec<_> = desk.windows.iter().map(|(tool, _)| *tool).collect();
    for tool in &tools {
        desk.toggle(*tool);
    }
    screen.run();
    let world = screen.state_mut().world_mut();
    for ship in ships {
        world.despawn(ship);
    }
    world.insert_resource(Focus(None));
    world.insert_resource(Observer::default());
    screen.run();
    screen.get_by_label("You are in no ship.");
    let world = screen.state().world();
    assert_eq!(world.resource::<Desk>().open, tools);
}

#[test]
fn a_click_changes_the_ship() {
    let (mut screen, [first, second]) = screen(Some(Tool::Ships));
    let focus = |screen: &Harness<App>| screen.state().world().resource::<Focus>().0;
    click(&mut screen, "GL-02");
    assert_eq!(focus(&screen), Some(second));
    let observer = screen.state().world().resource::<Observer>();
    assert_eq!(observer.cockpit(), Some(second));
    click(&mut screen, "Back to GL-01");
    assert_eq!(focus(&screen), Some(first));
}

// ANCHOR: test_date
#[test]
fn a_typed_date_moves_the_world() {
    let (mut screen, [ship, _]) = screen(Some(Tool::Time));
    let clock = |screen: &Harness<App>| {
        let clock = screen.state().world().resource::<Clock>();
        (clock.date(), clock.warp())
    };
    click(&mut screen, "10x");
    assert_eq!(clock(&screen).1, 10.0);
    // A date that is none changes nothing.
    let field = |screen: &mut Harness<App>, text: &str| {
        let field = screen.get_by_role(egui::accesskit::Role::TextInput);
        field.focus();
        field.type_text(text);
        screen.run();
    };
    field(&mut screen, "2030-01-");
    click(&mut screen, "Go there");
    assert_eq!(clock(&screen).0, MJD_J2000);
    let before = screen.state().world().get::<State>(ship).copied();
    field(&mut screen, "01 12:00");
    click(&mut screen, "Go there");
    let expected = utc_to_tt(Date::new(2030, 1, 1).at(12, 0, 0).mjd());
    assert!((clock(&screen).0 - expected).abs() < 1e-9);
    assert_ne!(screen.state().world().get::<State>(ship).copied(), before);
}
// ANCHOR_END: test_date

#[test]
fn the_camera_remembers_a_view() {
    let (mut screen, [ship, _]) = screen(Some(Tool::Camera));
    // Without the plugin of the camera nobody ties it to something else.
    let world = screen.state_mut().world_mut();
    let mut observer = world.resource_mut::<Observer>();
    observer.stand_up();
    observer.tie = Tie::Track(
        orbiter_core::camera::Tracker::default().tied(TrackMode::GlobalFrame),
        None,
    );
    screen.run();
    click(&mut screen, "Remember this view");
    let world = screen.state_mut().world_mut();
    assert_eq!(world.resource::<Presets>().0.len(), 1);
    world.resource_mut::<Observer>().sit_down(ship);
    screen.run();
    click(&mut screen, "GL-01, among the stars, 50°");
    let observer = screen.state().world().resource::<Observer>();
    assert!(matches!(observer.tie,
        Tie::Track(tracker, None) if tracker.mode() == TrackMode::GlobalFrame));
    click(&mut screen, "✖");
    assert!(screen.state().world().resource::<Presets>().0.is_empty());
}

#[test]
fn a_switch_shows_the_forces() {
    let (mut screen, _) = screen(Some(Tool::Helpers));
    assert!(screen.query_by_label("weight").is_none());
    click(&mut screen, "Forces on the ship");
    assert!(screen.state().world().resource::<Shown>().forces);
    screen.get_by_label("weight");
}

#[test]
fn the_controls_open_the_gear() {
    let (mut screen, [ship, _]) = screen(Some(Tool::Controls));
    let world = screen.state().world();
    let Switches(switches) = world.get::<Switches>(ship).expect("a glider");
    let count = switches.len();
    let buttons: Vec<_> = screen.get_all_by_label("Open").collect();
    assert_eq!(buttons.len(), count);
    let gear = switches
        .iter()
        .position(|switch| switch.device == orbiter_core::vessel::Device::Gear);
    buttons[gear.expect("a gear")].click();
    drop(buttons);
    screen.run();
    let world = screen.state().world();
    let states = world.get::<AnimationStates>(ship);
    let moving = states
        .expect("animations")
        .0
        .iter()
        .filter(|state| state.goal.is_some_and(|goal| goal > 0.5));
    assert_eq!(moving.count(), 1);
}

#[test]
fn a_button_holds_a_joint_of_the_arm() {
    let (mut screen, [ship, _]) = screen(Some(Tool::Controls));
    let world = screen.state_mut().world_mut();
    world.entity_mut(ship).insert(Arm::default());
    let mut states = AnimationStates::default();
    states.0.resize(17, Progress::default());
    world.entity_mut(ship).insert(states);
    screen.run();
    let button = screen.get_all_by_label("+").nth(1).expect("the shoulder");
    let at = button.rect().center();
    screen.event(egui::Event::PointerMoved(at));
    let press = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let held = |screen: &mut Harness<App>| {
        screen.step();
        let world = screen.state_mut().world_mut();
        std::mem::take(&mut world.resource_mut::<Held>().0)
    };
    screen.event(press(true));
    held(&mut screen);
    let shoulder = Control::Raise(Lever::Joint(Joint::ShoulderPitch));
    assert_eq!(held(&mut screen), [shoulder]);
    assert_eq!(held(&mut screen), [shoulder]);
    screen.event(press(false));
    held(&mut screen);
    assert_eq!(held(&mut screen), []);
}

// ANCHOR: test_editor
#[test]
fn the_editor_asks_before_a_ship_goes() {
    let (mut screen, _) = screen(Some(Tool::Editor));
    let ships = |screen: &mut Harness<App>| {
        let world = screen.state_mut().world_mut();
        world.query::<&Ship>().iter(world).count()
    };
    click(&mut screen, "Delete the ship");
    assert_eq!(ships(&mut screen), 2);
    click(&mut screen, "Really?");
    assert_eq!(ships(&mut screen), 1);
    // The last one stays, and the pilot reads why.
    click(&mut screen, "Delete the ship");
    click(&mut screen, "Really?");
    assert_eq!(ships(&mut screen), 1);
    assert!(screen.state().world().contains_resource::<Notice>());
}

#[test]
fn an_orbit_like_that_of_another_ship() {
    let (mut screen, [first, second]) = screen(Some(Tool::Editor));
    let place = |screen: &Harness<App>, ship| {
        screen
            .state()
            .world()
            .get::<State>(ship)
            .expect("a ship")
            .position
    };
    let before = place(&screen, second);
    assert!(place(&screen, first).distance(before) > 0.9e6);
    screen.get_by_value("–").click();
    screen.run();
    click(&mut screen, "GL-02");
    click(&mut screen, "Put it there");
    assert!(place(&screen, first).distance(before) < 1e-3);
}
// ANCHOR_END: test_editor

/// A folder of our own for the files of a test, which disappears at the end.
struct Home(std::path::PathBuf);

impl Home {
    fn new(name: &str) -> Self {
        let folder = format!("orbiter-{name}-{}", std::process::id());
        Self(std::env::temp_dir().join(folder))
    }

    fn open(&self, world: &mut World, film: Option<&str>) {
        world.insert_resource(Flights(Some(Places::below(&self.0))));
        let current = Current::new(
            "Two gliders 0003".to_owned(),
            film.map(ToOwned::to_owned),
            View::default(),
        );
        world.insert_resource(current);
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        // It may never have been made.
        std::fs::remove_dir_all(&self.0).ok();
    }
}

// ANCHOR: test_recorder
#[test]
fn a_flight_is_recorded_and_shown() {
    let home = Home::new("recorder");
    let (mut screen, [ship, _]) = screen(Some(Tool::Recorder));
    home.open(screen.state_mut().world_mut(), None);
    screen.run();
    let fly = |screen: &mut Harness<App>, steps: u32| {
        for _ in 0..steps {
            advance(screen.state_mut().world_mut(), 0.1);
        }
        screen.run();
    };
    let distance = |screen: &Harness<App>| {
        let state = screen.state().world().get::<State>(ship);
        state.expect("a ship").position.length()
    };
    screen.get_by_label_contains("Playback/Two gliders");
    click(&mut screen, "Record");
    fly(&mut screen, 50);
    screen.get_by_label("5 s");
    click(&mut screen, "Stop");
    let end = distance(&screen);
    let film = Recording::read(&Installation::new(&home.0), "Two gliders");
    let film = film.expect("the files");
    assert_eq!(film.tracks.len(), 2);
    assert!(home.0.join("Scenarios/Playback/Two gliders.scn").is_file());
    // Nobody overwrites it.
    screen.get_by_label_contains("Playback/Two gliders 2");

    fly(&mut screen, 50);
    let world = screen.state_mut().world_mut();
    playback::show(world, film, &|_| true);
    screen.run();
    fly(&mut screen, 49);
    screen.get_by_label("Notes on the screen");
    // Only the film decides how fast the time goes.
    grant(screen.state_mut().world_mut(), Wish::SpeedUp);
    assert_eq!(screen.state().world().resource::<Clock>().warp(), 1.0);
    fly(&mut screen, 1);
    assert!(
        (distance(&screen) - end).abs() < 1.0,
        "the same place again"
    );
    click(&mut screen, "Stop, and fly on from here");
    assert!(!screen.state().world().contains_resource::<Film>());
    screen.get_by_label("Record");
}
// ANCHOR_END: test_recorder

// ANCHOR: test_cues
#[test]
fn a_film_gets_a_note() {
    let home = Home::new("cues");
    let (mut screen, _) = screen(Some(Tool::Recorder));
    let world = screen.state_mut().world_mut();
    home.open(world, Some("Tour"));
    std::fs::create_dir_all(home.0.join("Flights/Tour")).expect("a folder");
    let film = Recording {
        events: vec![(9.0, Event::NoteOff)],
        ..Recording::default()
    };
    playback::show(world, film, &|_| true);
    screen.run();
    click(&mut screen, "Change the notes and views");
    click(&mut screen, "Note");
    let field = screen.get_by_role(egui::accesskit::Role::MultilineTextInput);
    field.focus();
    field.type_text(" It is short.");
    screen.run();
    click(&mut screen, "This view");
    click(&mut screen, "Delete");
    click(&mut screen, "Save");
    let text = std::fs::read_to_string(home.0.join("Flights/Tour/system.dat"));
    let text = text.expect("the file");
    assert_eq!(text, "0 NOTE A new note. It is short.\n9 NOTEOFF\n");
    let film = screen.state().world().resource::<Film>();
    assert_eq!(film.events().len(), 2);
    assert_eq!(film.caption.text, "A new note. It is short.");
}
// ANCHOR_END: test_cues

#[test]
fn the_meter_shows_the_worst_frame() {
    let (mut screen, _) = screen(Some(Tool::Meter));
    let mut gauge = Gauge::new(Gauge::FRAMES);
    for number in 0..101 {
        gauge.note(Part::Frame, if number == 50 { 0.1 } else { 0.02 });
    }
    screen.state_mut().insert_resource(gauge);
    screen.run();
    screen.get_by_label("50 frames per second, and each is 0.020 s for the ship");
    screen.get_by_label("100.00");
}

// ANCHOR: test_own_window
#[test]
fn a_plugin_has_a_window_that_changes_the_world() {
    #[derive(Resource)]
    struct Bell(u32);

    let (mut screen, _) = screen(Some(Tool::Functions));
    screen.state_mut().insert_resource(Bell(0)).add_window(
        "Bell",
        "Rings",
        |ui, world| {
            if ui.button("Ring").clicked() {
                world.resource_mut::<Bell>().0 += 1;
            }
        },
    );
    screen.run();
    click(&mut screen, "Bell");
    click(&mut screen, "Ring");
    assert_eq!(screen.state().world().resource::<Bell>().0, 1);
    // `Esc` closes it like every other window.
    screen.key_press(egui::Key::Escape);
    screen.run();
    assert!(screen.query_by_label("Ring").is_none());
}
// ANCHOR_END: test_own_window

// ANCHOR: test_questions
#[test]
fn an_instrument_asks_until_it_understands() {
    use egui::accesskit::Role;
    use orbiter_core::hud::Mode;
    use orbiter_core::mfd::Knob;
    use orbiter_core::scenario::Notes;
    use orbiter_sim::displays::{Displays, Side, press};

    let (mut screen, [ship, other]) = screen(None);
    let world = screen.state_mut().world_mut();
    let mut notes = Notes::default();
    notes.set("TYPE", "OAlign");
    let mut displays = world.resource_mut::<Displays>();
    displays.at_mut(Side::Right).open(&notes, &|_| None);
    press(world, Side::Right, Knob::Function(3), false);
    screen.run();
    let enter = |screen: &mut Harness<App>, text: &str| {
        screen.get_by_role(Role::TextInput).type_text(text);
        screen.run();
        screen.key_press(egui::Key::Enter);
        screen.run();
    };
    screen.get_by_label("Right display");
    enter(&mut screen, "28.5");
    // The second number is missing, and what is there stays there.
    screen.get_by_label_contains("does not know");
    enter(&mut screen, " 90");
    assert!(screen.query_by_role(Role::TextInput).is_none());
    let displays = screen.state().world().resource::<Displays>();
    let notes = displays.at(Side::Right).write(None, &|_| String::new());
    let notes = notes.expect("it is on");
    assert_eq!(notes.get("TGTELS"), Some("28.5000 90.0000"));

    // The head-up display asks for a body or for a ship, and it depends on its mode.
    let ask = |screen: &mut Harness<App>, mode, order| {
        let world = screen.state_mut().world_mut();
        world.resource_mut::<HeadUp>().mode = mode;
        grant(world, Wish::Ship(order));
        screen.run();
    };
    let world = screen.state_mut().world_mut();
    world.insert_resource(HeadUp::showing(Mode::Orbit));
    ask(&mut screen, Mode::Orbit, Order::HeadUpReference);
    enter(&mut screen, "moon");
    let moon = screen.state().world().resource::<Sky>().entities()[2];
    let seen = |screen: &Harness<App>| *screen.state().world().resource::<HeadUp>();
    assert_eq!(seen(&screen).reference, Some(moon));
    ask(&mut screen, Mode::Docking, Order::HeadUpTarget);
    enter(&mut screen, "gl-02");
    assert_eq!(seen(&screen).guide, Guide::Ship(other));
    assert_ne!(ship, other);

    // Nobody has to answer.
    ask(&mut screen, Mode::Docking, Order::HeadUpTarget);
    screen.key_press(egui::Key::Escape);
    screen.run();
    assert!(screen.query_by_role(Role::TextInput).is_none());
    assert_eq!(seen(&screen).guide, Guide::Ship(other));
    // This key belongs to the other mode, and there is nothing to ask in the third one.
    ask(&mut screen, Mode::Orbit, Order::HeadUpTarget);
    ask(&mut screen, Mode::Surface, Order::HeadUpReference);
    assert!(screen.query_by_role(Role::TextInput).is_none());
}
// ANCHOR_END: test_questions

// ANCHOR: test_terminal
#[test]
fn a_terminal_answers_and_remembers() {
    use egui::accesskit::Role;
    use orbiter_sim::advance;

    let (mut screen, _) = screen(None);
    let app = screen.state_mut();
    app.add_plugins((StatesPlugin, ScriptPlugin::default()))
        .init_state::<Stage>();
    scripts::plugin(app);
    let world = app.world_mut();
    world.init_resource::<Question>();
    world.resource_mut::<Desk>().toggle(Tool::Own("Terminal"));
    screen.run();
    let enter = |screen: &mut Harness<App>, line: &str| {
        let field = screen.get_by_role(Role::MultilineTextInput);
        field.focus();
        field.type_text(line);
        screen.run();
        screen.key_press(egui::Key::Enter);
        screen.run();
        advance(screen.state_mut().world_mut(), 0.1);
        screen.run();
    };
    enter(&mut screen, "x = 6 * 7");
    enter(&mut screen, "print('it is ' .. x)");
    screen.get_by_label("> x = 6 * 7");
    screen.get_by_label("it is 42");
    // Two steps back, and the same again.
    screen.key_press(egui::Key::ArrowUp);
    screen.run();
    screen.key_press(egui::Key::ArrowUp);
    screen.run();
    enter(&mut screen, " + 1");
    enter(&mut screen, "print('now ' .. x)");
    screen.get_by_label("now 43");

    // A script asks, and waits until somebody answers.
    enter(
        &mut screen,
        "print('Hello ' .. proc.wait_input('Your name?'))",
    );
    screen.get_by_label("Your name?");
    let field = screen.get_by_role(Role::TextInput);
    field.type_text("Ada");
    screen.run();
    screen.key_press(egui::Key::Enter);
    screen.run();
    assert!(screen.query_by_label("Your name?").is_none());
    advance(screen.state_mut().world_mut(), 0.1);
    screen.run();
    screen.get_by_label("Hello Ada");
}
// ANCHOR_END: test_terminal
