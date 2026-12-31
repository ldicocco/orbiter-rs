//! A cockpit as a room in the scene: where it is, what gives light in it, who sits
//! there, and the glass for the head-up display.
//!
//! New: in the original, the graphics client draws the cockpit.

use std::f64::consts::PI;

use bevy::camera::Exposure;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use orbiter_core::camera::{Aperture, Heading, View, Viewfinder};
use orbiter_core::glam::{DQuat, DVec2, DVec3};
use orbiter_core::mesh::{Corner, MeshGroup};
use orbiter_core::panel::{Area, Ray, cut};
use orbiter_sim::cabin::Crew;
use orbiter_sim::cockpit_light::CockpitLight;
use orbiter_sim::panels::{Chair, Lights, Room, VirtualCockpit};
use orbiter_sim::turning::Attitude;

use super::{
    Around, Board, Deck, InWindow, Interior, Moving, Paint, Shape, Slate, Workshop,
    sheet,
};
use crate::camera::{CurrentView, Observer};
use crate::frame;
use crate::input::{Action, Controls};
use crate::labels::Finder;
use crate::models::{self, Drawing, Sunlight, Texture};

/// Corners and triangles for the scene.
fn solid(corners: &[Corner], triangles: &[[u16; 3]]) -> Mesh {
    models::mesh(&MeshGroup {
        corners: corners.to_vec(),
        triangles: triangles.to_vec(),
        ..MeshGroup::default()
    })
}

// ANCHOR: build
/// A group that is somebody's body, by its number.
#[derive(Component, Clone, Copy)]
pub(super) struct Body(usize);

/// Something that shines when somebody turns on the light of the instruments.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shining {
    Button,
    Label,
}

/// A light in the room.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Lamp {
    /// The lamp above the pilot.
    Flood,
    /// What the walls throw back.
    Glimmer,
}

/// Something that shines by itself, whatever the camera does: a display or a letter.
fn shining(color: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: color,
        unlit: true,
        ..default()
    }
}

impl Workshop<'_> {
    /// Builds a room as soon as its files have been read.
    pub(super) fn build_room(
        &mut self,
        board: Entity,
        drawing: Drawing,
        room: &Room,
        commands: &mut Commands,
    ) {
        let Drawing { model, pictures } = drawing;
        let textures: Vec<_> = pictures
            .iter()
            .map(|picture| Some(Texture::new(picture.as_ref()?, &mut self.images)))
            .collect();
        let console = &room.console;
        for text in &console.sheets {
            let Some(area) = text.spot.area(&model.groups) else {
                continue;
            };
            let mut material = shining(Color::NONE);
            material.alpha_mode = AlphaMode::Blend;
            // The paper below a text is transparent, too, and as far away. Draw the
            // text last.
            material.depth_bias = 10.0;
            let paint = self.solid.add(material);
            let mesh = solid(&sheet(&area), &[[0, 1, 2], [3, 2, 1]]);
            commands.spawn((
                ChildOf(board),
                Mesh3d(self.meshes.add(mesh)),
                MeshMaterial3d(paint.clone()),
                NotShadowCaster,
                Slate::sheet(text, area, Paint::Solid(paint)),
            ));
        }
        // Sunlight comes from outside, where it meets the backs of the walls. The
        // camera must not see them, or it would see parts that are meant for other
        // seats.
        let two_sided = self.solid.add(StandardMaterial {
            cull_mode: None,
            ..default()
        });
        let moving = console.moving();
        let bodies: Vec<_> = room.chairs.iter().flat_map(|chair| &chair.body).collect();
        let groups = model.groups.into_iter().enumerate();
        for (number, group) in groups.filter(|(n, _)| !console.hidden.contains(n)) {
            let screen = console.screen(number);
            let index = group.material;
            let paint = index.and_then(|index| model.materials.get(index));
            let texture = group.texture;
            let texture = texture.and_then(|index| textures.get(index)?.as_ref());
            let material = models::material(paint, texture);
            let is_clear = material.alpha_mode == AlphaMode::Blend;
            let paint = match screen {
                Some(_) => shining(Color::BLACK),
                None => material,
            };
            let paint = self.solid.add(paint);
            let added = moving.get(&number).copied();
            let shape = Shape::new(group, added.unwrap_or_default(), solid);
            let mesh = self.meshes.add(shape.mesh(&shape.corners));
            let body = bodies.contains(&&number).then_some(Body(number));
            if !is_clear {
                let mut shadow = commands.spawn((
                    ChildOf(board),
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(two_sided.clone()),
                    models::SHADOWS_ONLY,
                    NoFrustumCulling,
                ));
                if let Some(body) = body {
                    shadow.insert(body);
                }
            }
            let mut part = commands.spawn((
                ChildOf(board),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(paint.clone()),
                NotShadowCaster,
            ));
            if let Some(body) = body {
                part.insert(body);
            }
            if let Some(Lights { shining, .. }) = &room.lights {
                let mut kinds = shining.iter().zip([Shining::Button, Shining::Label]);
                if let Some((_, kind)) = kinds.find(|(paint, _)| index == Some(**paint))
                {
                    part.insert(kind);
                }
            }
            if let Some(side) = screen {
                part.insert(Slate::display(side, &shape.corners, Paint::Solid(paint)));
            }
            if added.is_some() {
                part.insert((Moving::new(number, shape, mesh), NoFrustumCulling));
            }
        }
        let light = PointLight {
            intensity: 0.0,
            range: 3.0,
            ..default()
        };
        let pilot = room.chairs.first().map_or(DVec3::ZERO, |chair| chair.eyes);
        // The middle of the room is behind the pilot.
        let glimmer = Some((Lamp::Glimmer, pilot - 0.8 * DVec3::Z));
        let flood = room
            .lights
            .as_ref()
            .map(|lights| (Lamp::Flood, lights.lamp));
        for (lamp, place) in glimmer.into_iter().chain(flood) {
            let place = Transform::from_translation(frame::direction(place));
            commands.spawn((ChildOf(board), lamp, light, place));
        }
    }
}
// ANCHOR_END: build

// ANCHOR: place
/// Puts the room around the eyes. The view is already relative to the ship: no large
/// numbers are subtracted, and nothing trembles.
pub(super) fn place(
    now: Res<CurrentView>,
    ships: Query<&Attitude>,
    mut boards: Query<(&Board, &mut Transform)>,
) {
    for (board, mut transform) in &mut boards {
        if let (Interior::Room(_), Ok(Attitude(turning))) =
            (board.interior, ships.get(board.ship))
        {
            transform.translation = frame::direction(-now.0.position);
            transform.rotation = frame::rotation(turning.attitude);
        }
    }
}
// ANCHOR_END: place

// ANCHOR: seat
/// Sits down on the seat beside this one, if somebody asks for it.
/// C++: `Pane::SwitchPanel`.
pub(super) fn change_seat(
    controls: Controls,
    cockpits: Query<&VirtualCockpit>,
    mut deck: ResMut<Deck>,
    mut observer: ResMut<Observer>,
) {
    use Action::{PanelAbove, PanelBelow, PanelToLeft, PanelToRight};
    let Some(ship) = observer.cockpit() else {
        return;
    };
    let around = deck.interior.around(None, cockpits.get(ship).ok());
    let Around::Room(_, chair) = around else {
        return;
    };
    let keys = [PanelToLeft, PanelToRight, PanelAbove, PanelBelow];
    let mut pairs = keys.into_iter().zip(chair.neighbors);
    let next = pairs.find_map(|(key, seat)| seat.filter(|_| controls.asks_for(key)));
    if let Some(seat) = next {
        deck.interior = Interior::Room(seat);
        observer.sit_down(ship);
    }
}

/// Shows the people who are there, except the one through whose eyes we look.
pub(super) fn seat(
    shown: InWindow,
    crews: Query<&Crew>,
    mut bodies: Query<(&Body, &mut Visibility)>,
) {
    let Some((ship, Interior::Room(seat), _)) = shown.get() else {
        return;
    };
    let Around::Room(room, _) = shown.around() else {
        return;
    };
    let unseen: Vec<_> = room.unseen(crews.get(ship).ok(), seat).collect();
    for (Body(group), mut visibility) in &mut bodies {
        visibility.set_if_neq(if unseen.contains(group) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}
// ANCHOR_END: seat

// ANCHOR: lighten
/// Lets the lamps and the labels shine as the pilot has turned them on.
pub(super) fn lighten(
    shown: InWindow,
    lights: Query<&CockpitLight>,
    camera: Single<&Exposure, With<Camera3d>>,
    mut lamps: Query<(&Lamp, &mut PointLight)>,
    parts: Query<(&Shining, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    /// The part of the full light that is always there: what comes through the windows and
    /// is thrown back by the walls.
    const GLIMMER: f64 = 0.12;
    let Some(ship) = shown.observer.cockpit() else {
        return;
    };
    // A ship without such lights has only the glimmer.
    let light = lights.get(ship).copied().unwrap_or_default();
    // How much light makes white paper white in the picture, in lux.
    let white = 1.2 * PI * f64::from(camera.ev100).exp2();
    // The original's lamp becomes weaker with three times the square of the distance.
    let flood = light.shining_lamp().unwrap_or_default();
    let flood = flood.map(|part| part / 3.0);
    for (lamp, mut source) in &mut lamps {
        let color = match lamp {
            Lamp::Flood => flood,
            Lamp::Glimmer => [GLIMMER; 3],
        };
        let [red, green, blue] = color.map(|part| part as f32);
        // A lamp of 4π lumens gives one lux at a distance of one meter.
        source.intensity = (4.0 * PI * white) as f32;
        source.color = Color::linear_rgb(red, green, blue);
    }

    let dim = LinearRgba::rgb(0.15, 0.15, 0.15);
    for (shining, MeshMaterial3d(paint)) in &parts {
        let labels = light.shining_labels();
        let color = match (shining, labels) {
            (_, None) => dim,
            (Shining::Button, Some(_)) => LinearRgba::rgb(0.6, 0.6, 0.6),
            (Shining::Label, Some(color)) => {
                let [red, green, blue] = color.map(|part| part as f32);
                LinearRgba::rgb(red, green, blue)
            }
        };
        let is_old = |material: &StandardMaterial| material.emissive == color;
        if materials.get(paint).is_none_or(is_old) {
            continue;
        }
        if let Some(mut material) = materials.get_mut(paint) {
            material.emissive = color;
        }
    }
}
// ANCHOR_END: lighten

/// The shadows of window frames need a finer grid than those of ships on the ground.
/// Every flight has a lamp of its own.
pub(super) fn fit_shadows(
    shown: InWindow,
    sun: Single<Entity, With<Sunlight>>,
    mut fitted: Local<Option<(Entity, bool)>>,
    mut commands: Commands,
) {
    let is_inside = matches!(shown.around(), Around::Room(..));
    let now = Some((*sun, is_inside));
    if *fitted != now {
        *fitted = now;
        commands.entity(*sun).insert(models::shadows(is_inside));
    }
}

/// Where the eyes are and what they see, in the axes of a ship.
#[derive(SystemParam)]
pub(super) struct Sight<'w, 's> {
    now: Res<'w, CurrentView>,
    finder: Option<Res<'w, Finder>>,
    ships: Query<'w, 's, &'static Attitude>,
}

impl Sight<'_, '_> {
    /// The line from the eyes through a place of the window.
    pub(super) fn ray(&self, ship: Entity, place: Vec2) -> Option<Ray> {
        let Finder(finder) = **self.finder.as_ref()?;
        let to_ship = self.ships.get(ship).ok()?.0.attitude.inverse();
        Some(Ray {
            from: to_ship * self.now.0.position,
            way: to_ship * finder.through(place.as_dvec2().into()),
        })
    }
}

// ANCHOR: pane
/// The glass in front of the pilot. Its marks are as far away as the stars: whoever
/// moves the head sees them stay before the stars, and move over the glass.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pane {
    area: Area,
    attitude: DQuat,
    /// The eyes, relative to the ship and in its axes.
    eyes: DVec3,
    /// What a projector sees that looks through the glass from the seat.
    pub(crate) finder: Viewfinder,
}

impl Pane {
    /// The glass in front of a seat, for a ship with this attitude at this position. It
    /// shows the same from every seat behind it, as if it were seen from the first one.
    pub(crate) fn new(
        [front, own]: [&Chair; 2],
        view: &View,
        attitude: DQuat,
        ship: DVec3,
    ) -> Option<Self> {
        /// The height of the display, in pixels of the original's.
        const SIZE: f64 = 512.0;
        let area = own.glass?;
        let seat = if front.glass == own.glass {
            front.eyes
        } else {
            own.eyes
        };
        // The projector looks at the middle of the glass, which need not be straight ahead.
        let to_middle = area.corner + 0.5 * (area.right + area.down) - seat;
        let half = 0.5 * area.down.length() / to_middle.length();
        Some(Self {
            area,
            attitude,
            eyes: attitude.inverse() * view.position,
            finder: Viewfinder {
                view: View {
                    position: ship + attitude * seat,
                    attitude: attitude * Heading::toward(to_middle).rotation(),
                },
                aperture: Aperture::new(half.atan()),
                size: [SIZE; 2],
            },
        })
    }

    /// A stroke of the display as lines on the glass, relative to the eyes.
    pub(crate) fn show(
        &self,
        stroke: impl IntoIterator<Item = DVec2>,
    ) -> impl Iterator<Item = Vec<DVec3>> {
        let on_glass = stroke.into_iter().map(|point| {
            let way = self.finder.through(point.into());
            let ray = Ray {
                from: self.eyes,
                way: self.attitude.inverse() * way,
            };
            self.area.meet(ray).map(|(_, place)| place)
        });
        cut(on_glass).into_iter().map(|line| {
            let points = line.into_iter().map(|place| {
                let Area {
                    corner,
                    right,
                    down,
                } = self.area;
                let point = corner + place.x * right + place.y * down;
                self.attitude * (point - self.eyes)
            });
            points.collect()
        })
    }
}
// ANCHOR_END: pane

#[cfg(test)]
mod tests {
    use orbiter_sim::panels::cockpit::room;

    use super::*;

    /// A mark stays before the same star when the head moves, until the glass ends.
    #[test]
    fn marks_are_as_far_away_as_the_stars() {
        let room = room(false);
        let attitude = DQuat::from_rotation_y(0.7) * DQuat::from_rotation_x(-0.2);
        let mark = DVec2::new(200.0, 300.0);
        // The direction from the eyes, and the place in the ship.
        let look = |shift: DVec3| {
            let eyes = room.chairs[0].eyes + shift;
            let view = View {
                position: attitude * eyes,
                attitude,
            };
            let seats = [&room.chairs[0]; 2];
            let pane = Pane::new(seats, &view, attitude, DVec3::ZERO)?;
            let lines: Vec<_> = pane.show([mark, mark + 5.0]).collect();
            let way = lines.first()?[0];
            Some((way, eyes + attitude.inverse() * way))
        };
        let (way, place) = look(DVec3::ZERO).expect("on the glass");
        assert!((0.25..0.35).contains(&way.length()), "{way}");
        for shift in [DVec3::X * 0.03, DVec3::Y * -0.02, DVec3::Z * 0.1] {
            let (new_way, new_place) = look(shift).expect("still on the glass");
            assert!(new_way.normalize().distance(way.normalize()) < 1e-12);
            // Whoever moves aside sees the mark move over the glass just as far.
            let aside = shift.with_z(0.0).length();
            let moved = new_place.distance(place);
            assert!((moved - aside).abs() < 1e-12 || shift.z > 0.0, "{moved}");
            assert!(moved > 0.001);
        }
        assert_eq!(look(DVec3::X * 0.2), None);
    }
}
