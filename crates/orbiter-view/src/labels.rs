//! Marks and names for things that are too small to see, and what a click hits.
//!
//! New: in the original the names in the sky are drawn by the graphics client, and
//!   nothing in the scene can be clicked.

use bevy::ecs::query::QueryData;
use bevy::ecs::system::SystemParam;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::ui::UiSystems;
use orbiter_core::camera::{View, Viewfinder};
use orbiter_core::glam::DVec3;
use orbiter_core::sunlight::Ball;
use orbiter_sim::State;
use orbiter_sim::celestials::{Celestial, Orbits, Radius};
use orbiter_sim::session::{BeginFlight, OfFlight};
use orbiter_sim::ships::Ship;
use orbiter_sim::vessels::Hull;

use crate::camera::{CurrentView, Observer, PointerIsTaken};
use crate::lines::{Shown, Sky, read_sky};
use crate::panels::flat::BehindPanels;
use crate::{Eye, Look};

// ANCHOR: finder
/// Where things are in the window at this moment.
#[derive(Resource, Clone, Copy, Debug)]
pub(crate) struct Finder(pub(crate) Viewfinder);

pub(crate) fn look_through(
    window: Single<&Window>,
    eye: Res<Eye>,
    now: Res<CurrentView>,
    observer: Res<Observer>,
    mut commands: Commands,
) {
    commands.insert_resource(Finder(Viewfinder {
        view: View {
            position: eye.0,
            ..now.0
        },
        aperture: observer.aperture,
        size: [window.width(), window.height()].map(f64::from),
    }));
}
// ANCHOR_END: finder

// ANCHOR: seen
/// Where a body is in the window. Without this component it is not in the picture.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    /// The center, in pixels from the upper left corner.
    pub center: Vec2,
    /// The radius of the disk, or of a ball around the ship, in pixels.
    pub radius: f32,
}

/// Anything with a name in the scene.
type Named = Or<(With<Celestial>, With<Ship>)>;

/// What we ask about a body before it is drawn.
#[derive(QueryData)]
struct Body {
    entity: Entity,
    state: &'static State,
    radius: Option<&'static Radius>,
    hull: Option<&'static Hull>,
    orbits: Option<&'static Orbits>,
}

impl BodyItem<'_, '_> {
    /// The body as a ball that can hide others. A ship is a point.
    fn ball(&self) -> Ball {
        Ball {
            position: self.state.position,
            radius: self.radius.map_or(0.0, |radius| radius.0),
        }
    }
}

/// Finds out which bodies are in the picture.
fn see(
    finder: Res<Finder>,
    observer: Res<Observer>,
    bodies: Query<Body, Named>,
    mut commands: Commands,
) {
    /// A moon this close to its planet has no room for a mark of its own.
    const CROWDED: f32 = 25.0;
    let Finder(finder) = *finder;
    let eye = finder.view.position;
    let center = |position: DVec3| {
        let [x, y] = finder.point(position)?;
        Some(Vec2::new(x as f32, y as f32))
    };
    let seen = |body: &BodyItem| {
        if observer.cockpit() == Some(body.entity) {
            return None;
        }
        let ball = body.ball();
        let here = center(ball.position)?;
        let planet = body.orbits.and_then(|orbits| bodies.get(orbits.0).ok());
        let planet = planet.and_then(|planet| center(planet.state.position));
        if planet.is_some_and(|planet| planet.distance(here) < CROWDED) {
            return None;
        }
        let point = Ball {
            radius: 1.0,
            ..ball
        };
        let is_hidden = bodies.iter().any(|other| {
            other.entity != body.entity && point.covered_by(other.ball(), eye) > 0.5
        });
        let distance = ball.position.distance(eye);
        let size = body.hull.map_or(ball.radius, |hull| hull.size);
        let radius = finder.aperture.pixels(size, distance, finder.size[1]);
        (!is_hidden).then_some(Seen {
            center: here,
            radius: radius as f32,
        })
    };
    for body in &bodies {
        let mut entity = commands.entity(body.entity);
        match seen(&body) {
            Some(seen) => entity.insert(seen),
            None => entity.remove::<Seen>(),
        };
    }
}
// ANCHOR_END: seen

// ANCHOR: labels
/// The mark and the name of a body, in the window.
#[derive(Component)]
struct Label(Entity);

/// The ring that marks a body which is smaller than itself.
#[derive(Component)]
struct Mark;

impl Mark {
    /// The radius, in pixels.
    const RADIUS: f32 = 5.0;
}

/// A body that has just come into the world.
type New = (Added<State>, Named);

fn add_labels(bodies: Query<(Entity, &Name, Has<Ship>), New>, mut commands: Commands) {
    for (body, name, is_ship) in &bodies {
        let color = if is_ship {
            Color::srgb(0.6, 0.95, 0.65)
        } else {
            Color::srgb(0.8, 0.85, 0.95)
        };
        let ring = Node {
            width: px(2.0 * Mark::RADIUS),
            height: px(2.0 * Mark::RADIUS),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::MAX,
            ..default()
        };
        commands.spawn((
            Label(body),
            in_the_sky(),
            children![
                (Mark, ring, BorderColor::all(color.with_alpha(0.7))),
                (
                    writing(name.as_str(), 12.0, color),
                    Node {
                        margin: UiRect::left(px(4)),
                        ..default()
                    },
                ),
            ],
        ));
    }
}

/// Something at a place in the scene, under all windows of the program.
fn in_the_sky() -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        ..default()
    };
    (
        BehindPanels,
        node,
        Visibility::Hidden,
        GlobalZIndex(-1),
        OfFlight,
    )
}

fn writing(text: &str, size: f32, color: Color) -> impl Bundle {
    let font = TextFont {
        font_size: FontSize::Px(size),
        ..default()
    };
    (
        Text::new(text),
        font,
        TextColor(color),
        TextLayout::no_wrap(),
    )
}

/// Puts the labels where the bodies are.
fn move_labels(
    shown: Res<Shown>,
    finder: Res<Finder>,
    bodies: Query<(Entity, Option<&Seen>), Named>,
    mut labels: Query<(Entity, &Label, &Children, &mut Node, &mut Visibility)>,
    mut marks: Query<&mut Visibility, (With<Mark>, Without<Label>)>,
    mut commands: Commands,
) {
    /// The height of a name, in pixels.
    const LINE: f32 = 15.0;
    let largest = finder.0.size[1] as f32 / 2.0;
    for (entity, label, children, mut node, mut visibility) in &mut labels {
        let Ok((body, seen)) = bodies.get(label.0) else {
            // The body is gone, for example because another scenario has begun.
            commands.entity(entity).despawn();
            continue;
        };
        let seen = seen.filter(|seen| shown.names && seen.radius < largest);
        visibility.set_if_neq(if seen.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let Some(Seen { center, radius }) = seen.copied() else {
            continue;
        };
        // The name of something large is at its upper right edge, without a ring.
        let is_small = radius < Mark::RADIUS;
        let aside = if is_small { 0.0 } else { 0.72 * radius };
        // Ships that are docked to each other have one place. Their names form a list.
        let above = bodies.iter().filter(|(other, seen)| {
            *other < body && seen.is_some_and(|seen| seen.center.distance(center) < 8.0)
        });
        let line = LINE * above.count() as f32;
        node.left = px(center.x + aside - Mark::RADIUS);
        node.top = px(center.y - aside - Mark::RADIUS + line);
        let mut marks = marks.iter_many_mut(children);
        while let Some(Ok(mut mark)) = marks.fetch_next() {
            mark.set_if_neq(if is_small {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}
// ANCHOR_END: labels

/// The name of a constellation, and its direction.
#[derive(Component)]
struct SkyLabel(DVec3);

fn add_sky_labels(sky: Res<Sky>, mut commands: Commands) {
    for (direction, name) in &sky.0.names {
        let color = Color::srgb(0.6, 0.5, 0.4);
        commands.spawn((
            SkyLabel(*direction),
            in_the_sky(),
            children![writing(name, 11.0, color)],
        ));
    }
}

fn move_sky_labels(
    shown: Res<Shown>,
    finder: Res<Finder>,
    mut labels: Query<(&SkyLabel, &mut Node, &mut Visibility)>,
) {
    for (label, mut node, mut visibility) in &mut labels {
        let place = finder.0.direction(label.0).filter(|_| shown.sky);
        visibility.set_if_neq(match place {
            Some([x, y]) => {
                [node.left, node.top] = [px(x as f32), px(y as f32)];
                Visibility::Inherited
            }
            None => Visibility::Hidden,
        });
    }
}

// ANCHOR: click
/// The smallest thing under the pointer. Small ones are easy to hit.
fn hit<T>(pointer: Vec2, things: impl IntoIterator<Item = (T, Seen)>) -> Option<T> {
    let near = things.into_iter().filter(|(_, seen)| {
        seen.center.distance(pointer) < seen.radius.max(2.5 * Mark::RADIUS)
    });
    near.min_by(|(_, a), (_, b)| a.radius.total_cmp(&b.radius))
        .map(|(thing, _)| thing)
}

/// The left button of the mouse, as far as it does not move the camera.
#[derive(SystemParam)]
struct Clicks<'w, 's> {
    buttons: Res<'w, ButtonInput<MouseButton>>,
    motion: Res<'w, AccumulatedMouseMotion>,
    window: Single<'w, 's, &'static Window>,
    taken: Res<'w, PointerIsTaken>,
    /// How far the mouse has moved while the button was down.
    way: Local<'s, f32>,
}

impl Clicks<'_, '_> {
    /// The place of a click that has just ended.
    fn get(&mut self) -> Option<Vec2> {
        /// A hand is never quite still.
        const STILL: f32 = 4.0;
        if self.buttons.just_pressed(MouseButton::Left) {
            *self.way = if self.taken.is_taken() {
                f32::INFINITY
            } else {
                0.0
            };
        }
        *self.way += self.motion.delta.length();
        let is_click =
            self.buttons.just_released(MouseButton::Left) && *self.way < STILL;
        self.window.cursor_position().filter(|_| is_click)
    }
}

/// Travels to a body on which somebody clicks. A pilot stays in the cockpit.
fn click(
    mut clicks: Clicks,
    seen: Query<(Entity, &Seen)>,
    now: Res<CurrentView>,
    mut observer: ResMut<Observer>,
) {
    if observer.cockpit().is_some() {
        return;
    }
    let things = seen.iter().map(|(body, seen)| (body, *seen));
    if let Some(body) = clicks.get().and_then(|pointer| hit(pointer, things)) {
        observer.travel_to(body, &now);
    }
}
// ANCHOR_END: click

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(BeginFlight, add_sky_labels.after(read_sky))
        .add_systems(Update, click)
        .add_systems(
            PostUpdate,
            (
                look_through,
                (see, add_labels),
                (move_labels, move_sky_labels),
            )
                .chain()
                .after(Look)
                .before(UiSystems::Layout),
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moon_in_front_of_its_planet_can_be_hit() {
        let seen = |x, radius| Seen {
            center: Vec2::new(x, 100.0),
            radius,
        };
        let things = [("Jupiter", seen(100.0, 80.0)), ("Io", seen(150.0, 1.0))];
        let hit = |x| hit(Vec2::new(x, 100.0), things);
        assert_eq!(hit(100.0), Some("Jupiter"));
        assert_eq!(hit(155.0), Some("Io"));
        assert_eq!(hit(300.0), None);
    }
}
