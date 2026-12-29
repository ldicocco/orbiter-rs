//! What people see besides the scene: two boxes of text, a list of bodies and a row of
//! buttons.
//!
//! Port of: Src/Orbiter/MenuInfoBar.cpp
//! Not ported: the menu, which opens dialogs (Volume 2); the counter of frames
//!
//! The original has the two boxes. The list and the buttons are new.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button, ScrollArea};
use orbiter_core::camera::TrackMode;
use orbiter_core::dates::{Date, tt_to_utc};
use orbiter_core::units::Distance;
use orbiter_sim::Clock;
use orbiter_sim::celestials::{Celestial, Orbits};
use orbiter_sim::ships::Ship;
use orbiter_view::camera::{CurrentView, Observer, PointerIsTaken, Tie, describe};
use orbiter_view::lines::Shown;

use crate::control::{Layer, Paused, Span, Wish, grant};

const TEXT: Color = Color::srgb(0.88, 0.91, 0.95);
const BOX: Color = Color::srgba(0.05, 0.07, 0.1, 0.7);
const LIT: Color = Color::srgba(0.25, 0.45, 0.7, 0.8);
const HOVERED: Color = Color::srgba(0.4, 0.5, 0.6, 0.5);

/// A window over the scene, where the mouse does not move the camera.
#[derive(Component)]
#[require(Hovered)]
struct Panel;

/// The text about the camera.
#[derive(Component)]
struct CameraText;

/// The text about the time.
#[derive(Component)]
struct TimeText;

/// The bodies to which one can travel.
#[derive(Component)]
struct BodyList;

// ANCHOR: widgets
/// A panel at a place in the window.
fn panel(place: Node) -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        padding: UiRect::axes(px(8), px(4)),
        ..place
    };
    (Panel, node, BackgroundColor(BOX))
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
    if let Ok(&wish) = wishes.get(click.entity) {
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
        panel(Node {
            left: px(0),
            ..corner.clone()
        }),
        children![(CameraText, text(""))],
    ));
    commands.spawn((
        panel(Node {
            right: px(0),
            ..corner
        }),
        children![(TimeText, text(""))],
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
        .insert(UiTransform::from_translation(Val2::percent(-50.0, 0.0)))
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
    };
    let field = 2.0 * observer.aperture.half_angle().to_degrees();
    let distance = Distance(now.0.position.length());
    let lines =
        format!("Tgt {target}\nCam {camera}\nFoV {field:.0} deg   Dst {distance}");
    text.set_if_neq(Text(lines));
}

/// The time in three lines. C++: `InfoTime::Display`.
fn write_time(
    clock: Res<Clock>,
    paused: Res<Paused>,
    mut text: Single<&mut Text, With<TimeText>>,
) {
    let date = clock.date();
    let speed = match clock.warp() {
        _ if paused.0 => "  Pause".to_owned(),
        1.0 => String::new(),
        warp if warp < 9.99 => format!("  {warp:.1}x"),
        warp => format!("  {warp:.0}x"),
    };
    let lines = format!(
        "{} UT\nMJD {date:.4} TT\nSim {:9.0}s{speed}",
        Date::from_mjd(tt_to_utc(date)),
        clock.now(),
    );
    text.set_if_neq(Text(lines));
}
// ANCHOR_END: readouts

// ANCHOR: list
/// The planet to which a body belongs: itself, or the one around which it goes, perhaps by way
/// of a moon.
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

/// Whoever begins to drag in a panel does not move the camera, and whoever begins outside does
/// not stop at a panel.
fn take_pointer(
    panels: Query<&Hovered, With<Panel>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut taken: ResMut<PointerIsTaken>,
) {
    if buttons.get_pressed().next().is_none() {
        taken.0 = panels.iter().any(Hovered::get);
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.add_observer(grant_on_click)
        .add_systems(Startup, build)
        .add_systems(
            Update,
            (write_camera, write_time, list_bodies, light, take_pointer),
        );
}
