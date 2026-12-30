//! What people see besides the scene: two boxes of text, a list of bodies and a row of
//! buttons.
//!
//! Port of: Src/Orbiter/MenuInfoBar.cpp
//!
//! The original has the two boxes. The list and the buttons are new. The menu at the upper
//! edge is in `desk.rs`, and the counter of frames in `gauge.rs`.

use std::time::Duration;

use bevy::ecs::query::QueryData;
use bevy::ecs::system::SystemParam;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, ScrollArea};
use bevy_egui::input::EguiWantsInput;
use orbiter_core::aerodynamics::AirControl;
use orbiter_core::camera::TrackMode;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::dates::{Date, tt_to_utc};
use orbiter_core::elements::Orbit;
use orbiter_core::gravity::StateVector;
use orbiter_core::mfd::ascent::MissionTime;
use orbiter_core::units::Distance;
use orbiter_core::vessel::{Device, Group};
use orbiter_sim::air::Rudders;
use orbiter_sim::animations::{AnimationStates, Switches};
use orbiter_sim::autopilots::Autopilot;
use orbiter_sim::celestials::{Celestial, Mass, Orbits, Radius, Sky};
use orbiter_sim::ground::Landed;
use orbiter_sim::pilot::{Focus, SmallThrusters};
use orbiter_sim::playback::Film;
use orbiter_sim::recorder::Recorder;
use orbiter_sim::session::{BeginFlight, OfFlight};
use orbiter_sim::ships::Ship;
use orbiter_sim::stack::Shuttle;
use orbiter_sim::vessels::{FedBy, Parts, Tank, Throttle, ThrusterGroup};
use orbiter_sim::{Clock, State};
use orbiter_view::camera::{CurrentView, Observer, PointerIsTaken, Tie, describe};
use orbiter_view::displays::{HEIGHT, Screen};
use orbiter_view::lines::Shown;
use orbiter_view::panels::{Around, Interiors};

use crate::control::{Layer, Paused, Span, Wish, grant};
use crate::desk::Desk;
use crate::pictures::{Curtain, take};

const TEXT: Color = Color::srgb(0.88, 0.91, 0.95);
const BOX: Color = Color::srgba(0.05, 0.07, 0.1, 0.7);
const LIT: Color = Color::srgba(0.25, 0.45, 0.7, 0.8);
const HOVERED: Color = Color::srgba(0.4, 0.5, 0.6, 0.5);

/// A window over the scene, where the mouse does not move the camera.
#[derive(Component, Default)]
#[require(Hovered, OfFlight)]
struct Panel;

/// The text about the camera.
#[derive(Component)]
struct CameraText;

/// The text about the time.
#[derive(Component)]
struct TimeText;

/// The text about the recorder, below the time.
#[derive(Component)]
struct RecorderText;

/// The text about the ship that we fly.
#[derive(Component)]
struct ShipText;

/// A box that is no part of the scene, and not on a picture of it.
#[derive(Component)]
struct Overlay;

/// Something at the lower edge of the window, where an instrument panel would be hidden.
#[derive(Component)]
struct OverInstruments;

/// The bodies to which one can travel.
#[derive(Component)]
struct BodyList;

/// Whether this flight does without boxes and buttons, for pictures.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Bare(pub(crate) bool);

/// The text about what has just happened.
#[derive(Component)]
struct NoticeText;

// ANCHOR: notice
/// Something that the pilot should know, and that disappears again after a few seconds.
/// C++: `oapiAddNotification`.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Notice {
    text: String,
    until: Duration,
}

impl Notice {
    /// A text that appears at this moment of the real time.
    pub(crate) fn new(text: String, now: Duration) -> Self {
        let until = now + Duration::from_secs(4);
        Self { text, until }
    }
}

fn write_notice(
    notice: Res<Notice>,
    time: Res<Time<Real>>,
    text: Single<(&mut Text, &ChildOf), With<NoticeText>>,
    mut boxes: Query<&mut Visibility>,
) {
    let is_new = time.elapsed() < notice.until;
    let (mut text, parent) = text.into_inner();
    if let Ok(mut visibility) = boxes.get_mut(parent.0) {
        visibility.set_if_neq(if is_new {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    text.set_if_neq(Text(notice.text.clone()));
}
// ANCHOR_END: notice

// ANCHOR: widgets
/// A panel at a place in the window.
fn panel(place: Node) -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        padding: UiRect::axes(px(8), px(4)),
        ..place
    };
    (Panel, Overlay, node, BackgroundColor(BOX))
}

fn text(text: impl Into<String>) -> impl Bundle {
    let font = TextFont {
        font_size: FontSize::Px(14.0),
        ..default()
    };
    (
        Text::new(text),
        font,
        TextColor(TEXT),
        TextLayout::no_wrap(),
    )
}

/// A button that asks for something when somebody clicks it.
fn button(name: &str, wish: Wish) -> impl Bundle {
    let node = Node {
        padding: UiRect::axes(px(6), px(2)),
        border_radius: BorderRadius::all(px(3)),
        ..default()
    };
    (
        Button,
        wish,
        Hovered::default(),
        node,
        BackgroundColor(Color::NONE),
        children![text(name)],
    )
}

fn grant_on_click(click: On<Activate>, wishes: Query<&Wish>, mut commands: Commands) {
    if let Ok(wish) = wishes.get(click.entity).cloned() {
        commands.queue(move |world: &mut World| grant(world, wish));
    }
}
// ANCHOR_END: widgets

fn build(mut commands: Commands) {
    let corner = Node {
        top: px(0),
        ..default()
    };
    commands.spawn((
        // The menu is above it.
        panel(Node {
            left: percent(50),
            top: px(34),
            ..default()
        }),
        UiTransform::from_translation(Val2::percent(-50.0, 0.0)),
        children![(NoticeText, text(""))],
    ));
    commands.spawn((
        panel(Node {
            left: px(0),
            ..corner.clone()
        }),
        children![(CameraText, text(""))],
    ));
    commands.spawn((
        panel(Node {
            right: px(0),
            flex_direction: FlexDirection::Column,
            ..corner
        }),
        children![(TimeText, text("")), (RecorderText, text(""))],
    ));
    commands.spawn((
        panel(Node {
            right: px(0),
            bottom: px(0),
            ..default()
        }),
        OverInstruments,
        children![(ShipText, text(""))],
    ));
    commands.spawn((
        BodyList,
        ScrollArea,
        panel(Node {
            left: px(0),
            top: px(80),
            max_height: percent(75),
            flex_direction: FlexDirection::Column,
            overflow: Overflow::scroll_y(),
            ..default()
        }),
    ));

    let bar = commands
        .spawn(panel(Node {
            bottom: px(0),
            left: percent(50),
            align_items: AlignItems::Center,
            column_gap: px(2),
            ..default()
        }))
        .insert((
            OverInstruments,
            UiTransform::from_translation(Val2::percent(-50.0, 0.0)),
        ))
        .id();
    let gap = || Node {
        width: px(14),
        ..default()
    };
    commands.entity(bar).with_children(|bar| {
        bar.spawn(button("<<", Wish::SlowDown));
        bar.spawn(button("||", Wish::Pause));
        bar.spawn(button(">>", Wish::SpeedUp));
        bar.spawn(gap());
        for (name, back, forward) in [
            ("year", Span::Months(-12), Span::Months(12)),
            ("month", Span::Months(-1), Span::Months(1)),
            ("day", Span::Hours(-24), Span::Hours(24)),
            ("hour", Span::Hours(-1), Span::Hours(1)),
        ] {
            bar.spawn(button("-", Wish::Later(back)));
            bar.spawn(text(name));
            bar.spawn(button("+", Wish::Later(forward)));
        }
        bar.spawn(button("now", Wish::Now));
        bar.spawn(gap());
        bar.spawn(button("orbits", Wish::Toggle(Layer::Orbits)));
        bar.spawn(button("names", Wish::Toggle(Layer::Names)));
        bar.spawn(button("sky", Wish::Toggle(Layer::Sky)));
    });
}

// ANCHOR: readouts
/// The camera in three lines. C++: `InfoTarget::Display`.
fn write_camera(
    observer: Res<Observer>,
    now: Res<CurrentView>,
    names: Query<&Name>,
    mut text: Single<&mut Text, With<CameraText>>,
) {
    let name = |body: Option<Entity>| {
        body.and_then(|body| names.get(body).ok())
            .map_or("-", Name::as_str)
    };
    let target = name(observer.target());
    let camera = match &observer.tie {
        Tie::Ground(planet, _) => format!("ground of {}", name(Some(*planet))),
        Tie::Track(tracker, other) => match tracker.mode() {
            mode @ (TrackMode::TargetTo | TrackMode::TargetFrom) => {
                format!("{} {}", describe(mode), name(*other))
            }
            mode => format!("track ({})", describe(mode)),
        },
        Tie::Cockpit(_) => "cockpit".to_owned(),
    };
    let field = 2.0 * observer.aperture.half_angle().to_degrees();
    let distance = match observer.cockpit() {
        Some(_) => String::new(),
        None => format!("   Dst {}", Distance(now.0.position.length())),
    };
    let lines = format!("Tgt {target}\nCam {camera}\nFoV {field:.0} deg{distance}");
    text.set_if_neq(Text(lines));
}

/// The time in three lines. C++: `InfoTime::Display`.
fn write_time(
    clock: Res<Clock>,
    paused: Res<Paused>,
    sky: Option<Res<Sky>>,
    mut text: Single<&mut Text, With<TimeText>>,
) {
    let date = clock.date();
    // The original closes the program at this date.
    let is_outside = sky.is_some_and(|sky| sky.is_outside(date));
    let source = if is_outside { "\nNo kernel" } else { "" };
    let speed = match clock.warp() {
        _ if paused.0 => "  Pause".to_owned(),
        1.0 => String::new(),
        warp if warp < 9.99 => format!("  {warp:.1}x"),
        warp => format!("  {warp:.0}x"),
    };
    let lines = format!(
        "{} UT\nMJD {date:.4} TT\nSim {:9.0}s{speed}{source}",
        Date::from_mjd(tt_to_utc(date)),
        clock.now(),
    );
    text.set_if_neq(Text(lines));
}
// ANCHOR_END: readouts

// ANCHOR: write_recorder
/// Whether somebody records or shows a film, and for how long. C++: `InfoTime::Display`,
/// where it is a red point or a yellow triangle.
fn write_recorder(
    clock: Res<Clock>,
    recorder: Option<Res<Recorder>>,
    film: Option<Res<Film>>,
    text: Single<(&mut Text, &mut TextColor, &mut Node), With<RecorderText>>,
) {
    let (mut text, mut color, mut node) = text.into_inner();
    let news = match (recorder, film) {
        (Some(recorder), _) => {
            let line = format!("REC {:9.0}s", recorder.length(&clock));
            Some((line, Color::srgb(1.0, 0.35, 0.3)))
        }
        (None, Some(film)) => {
            let line = format!("Film {:8.0}s of {:.0}s", film.time(&clock), film.end());
            Some((line, Color::srgb(1.0, 0.85, 0.3)))
        }
        (None, None) => None,
    };
    show_if(&mut node, news.is_some());
    if let Some((line, light)) = news {
        text.set_if_neq(Text(line));
        color.set_if_neq(TextColor(light));
    }
}

/// Without `is_shown`, a node takes no place.
fn show_if(node: &mut Mut<Node>, is_shown: bool) {
    let display = if is_shown {
        Display::Flex
    } else {
        Display::None
    };
    if node.display != display {
        node.display = display;
    }
}

/// Hides the boxes while a picture is taken that shall not have them.
fn draw_curtain(curtain: Res<Curtain>, mut boxes: Query<&mut Node, With<Overlay>>) {
    if curtain.is_changed() {
        for mut node in &mut boxes {
            show_if(&mut node, !curtain.0);
        }
    }
}
// ANCHOR_END: write_recorder

// ANCHOR: ship
/// The ship in which the pilot sits.
#[derive(QueryData)]
struct Flown {
    name: &'static Name,
    state: &'static State,
    orbits: &'static Orbits,
    parts: &'static Parts,
    small: &'static SmallThrusters,
    autopilot: &'static Autopilot,
    devices: Devices,
    landed: Has<Landed>,
}

/// Where the ship is, where its orbit goes, and what its engines do.
///
/// New: the original has this on the glass in front of the pilot and on its screens.
fn write_ship(
    focus: Res<Focus>,
    ships: Query<Flown>,
    centers: Query<(&Name, &State, &Radius, &Mass)>,
    gauges: Gauges,
    clock: Res<Clock>,
    mut text: Single<&mut Text, With<ShipText>>,
) {
    let write = || {
        let ship = ships.get(focus.0?).ok()?;
        let (center, middle, radius, mass) = centers.get(ship.orbits.0).ok()?;
        let state = StateVector::from(*ship.state) - StateVector::from(*middle);
        let height = |distance: f64| Distance(distance - radius.0).to_string();
        let orbit = Orbit::from_state(state, GRAVITATIONAL_CONSTANT * mass.0);
        let path = if ship.landed {
            format!("on {center}")
        } else {
            format!(
                "Low {:>7}  High {:>7}",
                height(orbit.periapsis_distance()),
                orbit.apoapsis_distance().map_or("-".to_owned(), height),
            )
        };
        let programs = ship.autopilot.programs().map(|program| program.to_string());
        Some(format!(
            "{} ({center})\nAlt {:>7}  Vel {:>7}\n{path}\n\
             Main {:>5.0}%  Fuel {:>5.0}%\n{}Thrusters {}\nAutopilot {}",
            ship.name,
            height(state.position.length()),
            Distance(state.velocity.length()).to_string(),
            100.0 * gauges.main_engine(ship.parts),
            100.0 * gauges.fuel(ship.parts),
            ship.devices.rows(clock.now()),
            ship.small,
            programs.collect::<Vec<_>>().join(", "),
        ))
    };
    // A box without a text disappears.
    text.set_if_neq(Text(write().unwrap_or_default()));
}
// ANCHOR_END: ship

/// What a pilot has to know about a ship before it lands.
#[derive(QueryData)]
struct Devices {
    switches: Option<&'static Switches>,
    states: Option<&'static AnimationStates>,
    rudders: Option<&'static Rudders>,
    shuttle: Option<&'static Shuttle>,
}

impl DevicesItem<'_, '_> {
    /// How far a device is open, from 0 to 1. `None` if the ship does not have it.
    fn state(&self, device: Device) -> Option<f64> {
        let Switches(all) = self.switches?;
        let switch = all.iter().find(|switch| switch.device == device)?;
        self.states?.states().get(switch.animation).copied()
    }

    /// The rows about those devices that the ship has. In a shuttle, the clock of the
    /// mission comes first.
    fn rows(&self, now: f64) -> String {
        let gear = self.state(Device::Gear).map(|state| {
            let place = match state {
                ..=0.0 => "up",
                1.0.. => "down",
                _ => "moves",
            };
            format!("Gear {place:>6}")
        });
        let brake = self.state(Device::AirBrake);
        let brake = brake.or(self.state(Device::Speedbrake));
        let brake = brake.map(|state| format!("Brake {:>4.0}%", 100.0 * state));
        let trim = self.rudders.map(|rudders| {
            let trim = rudders.set.level(AirControl::ElevatorTrim);
            format!("Trim {:>+5.0}%", 100.0 * trim)
        });
        let entries: Vec<_> = [gear, brake, trim].into_iter().flatten().collect();
        let rows = entries.chunks(2).map(|row| row.join("  ") + "\n");
        let mission = self.shuttle.map(|shuttle| {
            let time = MissionTime(shuttle.time(now).unwrap_or_default());
            format!("MET{time}  {}\n", shuttle.stage)
        });
        mission.into_iter().chain(rows).collect()
    }
}

/// The boxes at the lower edge.
type Below = (With<OverInstruments>, Without<BodyList>);

/// In the cockpit the lower corners belong to the displays or to the instruments, and the
/// list of bodies would hide what is in front of the window.
fn make_room(
    observer: Res<Observer>,
    interiors: Interiors,
    list: Single<&mut Visibility, With<BodyList>>,
    mut below: Query<(Entity, &mut Visibility), Below>,
    ship: Single<(&Text, &ChildOf), With<ShipText>>,
    mut nodes: Query<&mut Node>,
) {
    let shown = |is_shown| {
        if is_shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    let inside = observer.cockpit();
    let is_inside = inside.is_some();
    list.into_inner().set_if_neq(shown(!is_inside));
    // The instruments say the same, and the keys of the clock still work.
    let around = inside.map(|ship| interiors.around(ship));
    let has_console = around.is_some_and(|around| around.console().is_some());
    let (text, &ChildOf(ship)) = *ship;
    for (panel, mut visibility) in &mut below {
        let is_empty = panel == ship && text.is_empty();
        visibility.set_if_neq(shown(!has_console && !is_empty));
    }
    if let Ok(node) = nodes.get_mut(ship) {
        let bottom = if matches!(around, Some(Around::Glass)) {
            percent(100.0 * HEIGHT)
        } else {
            px(0)
        };
        node.map_unchanged(|node| &mut node.bottom)
            .set_if_neq(bottom);
    }
}

/// Reads the engines and the tanks of a ship.
#[derive(SystemParam)]
struct Gauges<'w, 's> {
    tanks: Query<'w, 's, &'static Tank>,
    groups: Query<'w, 's, &'static ThrusterGroup>,
    throttles: Query<'w, 's, &'static Throttle>,
    feeds: Query<'w, 's, &'static FedBy>,
}

impl Gauges<'_, '_> {
    /// How full all tanks are together, from 0 to 1. If the main engines drink from the
    /// tank of another ship, only this one counts.
    fn fuel(&self, parts: &Parts) -> f64 {
        let feed = self.main(parts).and_then(|one| self.feeds.get(one).ok());
        let foreign = feed.filter(|FedBy(tank)| parts.iter().all(|part| part != *tank));
        let own = parts.iter().filter(|_| foreign.is_none());
        let tanks = foreign.map(|FedBy(tank)| *tank).into_iter().chain(own);
        let tanks = tanks.filter_map(|part| self.tanks.get(part).ok());
        let [contents, capacity] =
            tanks.fold([0.0; 2], |[contents, capacity], tank| {
                [contents + tank.contents, capacity + tank.capacity]
            });
        // A tank can be as small as the battery of a drone.
        if capacity > 0.0 {
            contents / capacity
        } else {
            0.0
        }
    }

    /// The first main engine.
    fn main(&self, parts: &Parts) -> Option<Entity> {
        let mut groups = parts.iter().filter_map(|part| self.groups.get(part).ok());
        let main = groups.find(|group| group.kind == Group::Main)?;
        main.thrusters.first().copied()
    }

    /// Its level, from 0 to 1.
    fn main_engine(&self, parts: &Parts) -> f64 {
        let engine = self.main(parts);
        let throttle = engine.and_then(|engine| self.throttles.get(engine).ok());
        throttle.map_or(0.0, |throttle| throttle.level)
    }
}

// ANCHOR: list
/// The planet to which a body belongs: itself, or the one around which it goes, perhaps
/// by way of a moon.
fn planet_of(body: Entity, orbits: &Query<&Orbits>) -> Option<Entity> {
    let center = orbits.get(body).ok()?.0;
    if orbits.contains(center) {
        planet_of(center, orbits)
    } else {
        Some(body)
    }
}

/// Lists the Sun, the planets, the moons of the planet at which we look, and the ships.
fn list_bodies(
    observer: Res<Observer>,
    celestials: Query<(Entity, &Name, &Celestial)>,
    ships: Query<(Entity, &Name), With<Ship>>,
    orbits: Query<&Orbits>,
    list: Single<Entity, With<BodyList>>,
    mut last: Local<Option<(Option<Entity>, usize)>>,
    mut commands: Commands,
) {
    let family = observer
        .target()
        .and_then(|target| planet_of(target, &orbits));
    let state = (family, celestials.count() + ships.count());
    if last.replace(state) == Some(state) {
        return;
    }
    let mut rows: Vec<_> = celestials
        .iter()
        .filter_map(|(body, name, place)| {
            let center = orbits.get(body).ok().map(|orbits| orbits.0);
            let is_moon = center.is_some_and(|center| orbits.contains(center));
            let indent = if is_moon { "  " } else { "" };
            (!is_moon || center == family).then_some((
                *place,
                body,
                format!("{indent}{name}"),
            ))
        })
        .collect();
    rows.sort_unstable();
    let mut ships: Vec<_> = ships
        .iter()
        .map(|(ship, name)| (name.as_str(), ship))
        .collect();
    ships.sort_unstable();
    let rows = rows.iter().map(|(_, body, name)| (name.as_str(), *body));
    commands
        .entity(*list)
        .despawn_children()
        .with_children(|list| {
            for (name, body) in rows.chain(ships) {
                list.spawn(button(name, Wish::Visit(body)));
            }
        });
}
// ANCHOR_END: list

/// Lights the buttons that are on, and the one under the mouse.
fn light(
    paused: Res<Paused>,
    shown: Res<Shown>,
    observer: Res<Observer>,
    mut buttons: Query<(&Wish, &Hovered, &mut BackgroundColor)>,
) {
    for (wish, hovered, mut color) in &mut buttons {
        color.set_if_neq(BackgroundColor(if hovered.get() {
            HOVERED
        } else if wish.is_granted(*paused, *shown, observer.target()) {
            LIT
        } else {
            Color::NONE
        }));
    }
}

/// Whoever begins to drag in a panel does not move the camera, and whoever begins
/// outside does not stop at a panel.
fn take_pointer(
    panels: Query<&Hovered, With<Panel>>,
    desk: Res<Desk>,
    egui: Option<Res<EguiWantsInput>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut taken: ResMut<PointerIsTaken>,
) {
    let is_on_desk = || {
        let is_there = egui.is_some_and(|egui| egui.is_pointer_over_area());
        is_there && desk.is_busy()
    };
    if buttons.get_pressed().next().is_none() {
        taken.by_window = panels.iter().any(Hovered::get) || is_on_desk();
    }
}

pub(crate) fn plugin(app: &mut App) {
    // The mouse on a display does not move the camera either.
    app.register_required_components::<Screen, Panel>()
        .init_resource::<Notice>()
        .add_observer(grant_on_click)
        .init_resource::<Bare>()
        .add_systems(BeginFlight, build.run_if(|bare: Res<Bare>| !bare.0))
        .add_systems(
            Update,
            (
                write_camera,
                write_time,
                write_recorder,
                draw_curtain.after(take),
                (write_ship, make_room).chain(),
                list_bodies,
                light,
                take_pointer,
                write_notice,
            ),
        );
}
