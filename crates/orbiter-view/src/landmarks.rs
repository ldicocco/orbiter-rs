//! The names of cities, craters and bases, at their places on the ground.
//!
//! Port of: Src/Orbiter/Planet.cpp
//! Not ported: the shapes of the marks; a choice of single lists

use bevy::prelude::*;
use bevy::ui::UiSystems;
use orbiter_core::camera::Viewfinder;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::markers::MarkerList;
use orbiter_sim::bases::SurfaceBase;
use orbiter_sim::celestials::{Celestial, Radius, Rotation};
use orbiter_sim::session::{BeginFlight, OfFlight};
use orbiter_sim::{Clock, State};

use crate::Look;
use crate::globes::Pictures;
use crate::labels::{Finder, look_through};
use crate::lines::Shown;
use crate::panels::flat::BehindPanels;

// ANCHOR: component
/// Everything on the ground of a body that has a name, the most important ones first.
#[derive(Component, Clone, Debug, Default)]
struct Landmarks(Vec<Landmark>);

#[derive(Clone, Debug)]
struct Landmark {
    /// The place, in the axes of the body and in meters.
    place: DVec3,
    name: String,
    color: Color,
}

/// The colors of the lists, by their number in the file. New: those of the original belong
/// to its graphics client.
const COLORS: [Color; 6] = [
    Color::srgb(0.95, 0.95, 0.95),
    Color::srgb(0.95, 0.9, 0.6),
    Color::srgb(0.95, 0.65, 0.55),
    Color::srgb(0.65, 0.9, 0.65),
    Color::srgb(0.6, 0.85, 0.95),
    Color::srgb(0.9, 0.7, 0.95),
];
// ANCHOR_END: component

/// Reads the lists of all bodies when a flight begins.
fn read_landmarks(
    orbiter: Option<Res<Pictures>>,
    bodies: Query<(Entity, &Name, &Radius), With<Celestial>>,
    bases: Query<&SurfaceBase>,
    mut commands: Commands,
) {
    for (body, name, &Radius(radius)) in &bodies {
        let own = bases.iter().filter(|base| base.body == body);
        let own = own.map(|base| Landmark {
            place: base.base.place(radius).into(),
            name: base.base.name.clone(),
            color: COLORS[0],
        });
        let lists = orbiter.as_deref().map(|Pictures(orbiter)| {
            MarkerList::all(orbiter, name).unwrap_or_else(|error| {
                warn!("{name} has no landmarks: {error}");
                Vec::new()
            })
        });
        let marks = lists.into_iter().flatten().filter(|list| list.is_on);
        let marks = marks.flat_map(|list| {
            list.marks.into_iter().map(move |mark| {
                let [longitude, latitude] = mark.location.map(f64::to_radians);
                let place = Place {
                    longitude,
                    latitude,
                    radius,
                };
                Landmark {
                    place: place.into(),
                    name: mark.name,
                    color: COLORS[list.color],
                }
            })
        });
        let landmarks: Vec<_> = own.chain(marks).collect();
        if !landmarks.is_empty() {
            commands.entity(body).insert(Landmarks(landmarks));
        }
    }
}

// ANCHOR: choose
/// The room that names need in the window, in pixels.
const LINE: f64 = 16.0;
const LETTER: f64 = 7.3;
/// More names than this nobody reads.
const MOST: usize = 60;

/// A name that has its place in the window.
#[derive(Clone, Debug, PartialEq)]
struct Written<'a> {
    landmark: &'a str,
    color: Color,
    at: [f64; 2],
}

/// Chooses the names that can be read: on this side of the ground, inside the window, and
/// not on top of each other. Whoever comes first in the list has the place.
fn choose<'a>(
    finder: &Viewfinder,
    body: DVec3,
    marks: impl IntoIterator<Item = (DVec3, &'a Landmark)>,
) -> Vec<Written<'a>> {
    let mut chosen: Vec<Written> = Vec::new();
    for (away, landmark) in marks {
        let place = body + away;
        // The far side of a ball looks away from the eye.
        if away.dot(finder.view.position - place) <= 0.0 {
            continue;
        }
        let Some(at) = finder.point(place) else {
            continue;
        };
        let inside = |axis: usize| (0.0..finder.size[axis]).contains(&at[axis]);
        if !(inside(0) && inside(1)) {
            continue;
        }
        // The cross, a space, the name, and some room behind it.
        let width = |text: &str| 6.0 + LETTER * (2 + text.chars().count()) as f64;
        let is_free = chosen.iter().all(|other| {
            let [left, right] = if other.at[0] < at[0] {
                [other.at[0] + width(other.landmark), at[0]]
            } else {
                [at[0] + width(&landmark.name), other.at[0]]
            };
            left < right || (other.at[1] - at[1]).abs() > LINE
        });
        if is_free {
            chosen.push(Written {
                landmark: &landmark.name,
                color: landmark.color,
                at,
            });
        }
        if chosen.len() == MOST {
            break;
        }
    }
    chosen
}
// ANCHOR_END: choose

/// One of the texts that are used again in every picture.
#[derive(Component)]
struct Tag;

/// A body with landmarks.
type Marked<'a> = (&'a State, &'a Rotation, &'a Radius, &'a Landmarks);

/// Writes the names of the nearest body.
fn write_names(
    clock: Res<Clock>,
    shown: Res<Shown>,
    finder: Res<Finder>,
    bodies: Query<Marked>,
    mut tags: Query<(&mut Text, &mut TextColor, &mut Node, &mut Visibility), With<Tag>>,
    mut commands: Commands,
) {
    /// From this many radii away, all names together are a spot.
    const FARTHEST: f64 = 12.0;
    let Finder(finder) = *finder;
    let eye = finder.view.position;
    let height =
        |state: &State, radius: &Radius| state.position.distance(eye) / radius.0;
    let nearest = bodies
        .iter()
        .filter(|(state, _, radius, _)| {
            shown.places && height(state, radius) < FARTHEST
        })
        .min_by(|one, other| height(one.0, one.2).total_cmp(&height(other.0, other.2)));
    let names =
        nearest.map_or_else(Vec::new, |(state, rotation, _, Landmarks(all))| {
            let attitude = rotation.0.attitude_at(clock.date());
            let marks = all.iter().map(|mark| (attitude * mark.place, mark));
            choose(&finder, state.position, marks)
        });
    let missing = names.len().saturating_sub(tags.iter().count());
    for _ in 0..missing {
        // They appear in the next picture.
        commands.spawn(tag());
    }
    let mut names = names.into_iter();
    for (mut text, mut color, mut node, mut visibility) in &mut tags {
        let Some(name) = names.next() else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let words = format!("+ {}", name.landmark);
        if text.0 != words {
            text.0 = words;
        }
        color.set_if_neq(TextColor(name.color));
        let [x, y] = name.at.map(|pixels| pixels as f32);
        // The cross is at the place, and the name beside it.
        [node.left, node.top] = [px(x - 4.0), px(y - 8.0)];
        visibility.set_if_neq(Visibility::Inherited);
    }
}

fn tag() -> impl Bundle {
    let font = TextFont {
        font_size: FontSize::Px(12.0),
        ..default()
    };
    let node = Node {
        position_type: PositionType::Absolute,
        ..default()
    };
    (
        Tag,
        BehindPanels,
        Text::default(),
        font,
        TextLayout::no_wrap(),
        node,
        Visibility::Hidden,
        GlobalZIndex(-1),
        OfFlight,
    )
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(BeginFlight, read_landmarks).add_systems(
        PostUpdate,
        write_names
            .after(look_through)
            .after(Look)
            .before(UiSystems::Layout),
    );
}

#[cfg(test)]
mod tests {
    use orbiter_core::camera::{Aperture, View};
    use orbiter_core::glam::DQuat;

    use super::*;

    #[test]
    fn names_keep_their_distance() {
        // The eye is three radii in front of the ball, and looks along the z axis.
        let finder = Viewfinder {
            view: View {
                position: DVec3::Z * -3e6,
                attitude: DQuat::IDENTITY,
            },
            aperture: Aperture::default(),
            size: [1000.0, 800.0],
        };
        let mark = |name: &str, place: DVec3| Landmark {
            place: place.normalize() * 1e6,
            name: name.to_owned(),
            color: COLORS[0],
        };
        let marks = [
            mark("middle", -DVec3::Z),
            mark("beside", DVec3::new(0.01, 0.0, -1.0)),
            mark("above", DVec3::new(0.0, 0.5, -1.0)),
            mark("behind", DVec3::Z),
        ];
        let marks = marks.iter().map(|mark| (mark.place, mark));
        let chosen = choose(&finder, DVec3::ZERO, marks);
        let names: Vec<_> = chosen.iter().map(|name| name.landmark).collect();
        assert_eq!(names, ["middle", "above"]);
        assert_eq!(chosen[0].at, [500.0, 400.0]);
        assert!(chosen[1].at[1] < 400.0);
    }
}
