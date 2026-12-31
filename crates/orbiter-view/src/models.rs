//! Ships in the scene: their meshes, their materials, the parts that move, and the
//! sunlight.
//!
//! New: in the original this is the work of the graphics client.
//!
//! A ship is an entity of `orbiter-sim`. Here it gets a child for every group of its
//! meshes.

use std::collections::BTreeMap;
use std::f64::consts::PI;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::ecs::system::SystemParam;
use bevy::image::{ImageAddressMode, ImageSampler};
use bevy::light::{CascadeShadowConfig, CascadeShadowConfigBuilder};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use orbiter_core::files::{FileError, Installation};
use orbiter_core::glam::{DAffine3, DVec3};
use orbiter_core::mesh::{MeshGroup, Model, Paint};
use orbiter_core::pictures::Picture;
use orbiter_core::sunlight::{Ball, illuminance};
use orbiter_sim::State;
use orbiter_sim::animations::{AnimationStates, Hidden, Shape};
use orbiter_sim::celestials::{Celestial, Orbits, Radius};
use orbiter_sim::session::{BeginFlight, FlightResources, OfFlight};
use orbiter_sim::turning::Attitude;

use crate::air::{Airs, Coat, Daylights};
use crate::globes::{self, Pictures};
use crate::{Eye, Place, frame};

// ANCHOR: mesh
/// The triangles of a group for Bevy.
///
/// Both worlds show the same triangle at the same place. But Direct3D sees the front of a
/// triangle whose corners are clockwise, and Bevy the front of one whose corners are
/// counterclockwise: so two of the corners change their places.
pub(crate) fn mesh(group: &MeshGroup) -> Mesh {
    let corners = || group.corners.iter();
    let triangles = group.triangles.iter().flat_map(|&[a, b, c]| [a, c, b]);
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        corners()
            .map(|corner| frame::direction(corner.place))
            .collect::<Vec<_>>(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        corners()
            .map(|corner| frame::direction(corner.normal))
            .collect::<Vec<_>>(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        corners()
            .map(|corner| corner.picture.as_vec2())
            .collect::<Vec<_>>(),
    )
    .with_inserted_indices(Indices::U16(triangles.collect()))
}
// ANCHOR_END: mesh

// ANCHOR: paint
/// An old material as one of Bevy's.
pub(crate) fn material(
    paint: Option<&Paint>,
    picture: Option<&Texture>,
) -> StandardMaterial {
    let color = |[red, green, blue, opacity]: [f64; 4]| {
        let parts = [red, green, blue, opacity].map(|part| part.clamp(0.0, 1.0) as f32);
        Color::srgba(parts[0], parts[1], parts[2], parts[3])
    };
    let white = Paint {
        diffuse: [1.0; 4],
        ..Paint::default()
    };
    let paint = paint.unwrap_or(&white);
    let image = picture.map(|picture| picture.image.clone());
    let opacity = match picture {
        _ if paint.diffuse[3] < 1.0 => AlphaMode::Blend,
        Some(picture) => picture.opacity,
        None => AlphaMode::Opaque,
    };
    StandardMaterial {
        base_color: color(paint.diffuse),
        base_color_texture: image.clone(),
        // The part of the light that a surface sends out itself is the same by day and by
        // night: Bevy does not multiply it with the exposure of the camera.
        emissive: color(paint.emissive).into(),
        emissive_texture: image,
        perceptual_roughness: paint.roughness() as f32,
        // Without a sharpness there is no bright spot at all.
        reflectance: if paint.sharpness > 0.0 { 0.5 } else { 0.0 },
        specular_tint: color(paint.specular),
        alpha_mode: opacity,
        ..default()
    }
}
// ANCHOR_END: paint

/// A picture on the graphics card.
pub(crate) struct Texture {
    pub(crate) image: Handle<Image>,
    opacity: AlphaMode,
}

impl Texture {
    /// Sends a picture there. It is repeated in both directions.
    pub(crate) fn new(picture: &Picture, images: &mut Assets<Image>) -> Self {
        let mut image = globes::image(picture);
        if let ImageSampler::Descriptor(sampler) = &mut image.sampler {
            sampler.address_mode_v = ImageAddressMode::Repeat;
        }
        Self {
            image: images.add(image),
            opacity: opacity(picture),
        }
    }
}

/// How to draw a picture whose pixels are not all opaque.
fn opacity(picture: &Picture) -> AlphaMode {
    let mut pixels = picture.pixels.iter().map(|[.., opacity]| *opacity);
    if pixels.clone().all(|opacity| opacity == 255) {
        AlphaMode::Opaque
    } else if pixels.all(|opacity| matches!(opacity, 0 | 255)) {
        // Holes with sharp edges, as between the bars of a fence.
        AlphaMode::Mask(0.5)
    } else {
        AlphaMode::Blend
    }
}

// ANCHOR: workshop
/// A mesh file and its pictures.
#[derive(Default)]
pub(crate) struct Drawing {
    pub(crate) model: Model,
    pub(crate) pictures: Vec<Option<Picture>>,
}

impl Drawing {
    /// Reads everything that belongs to a mesh. What cannot be read is left out.
    pub(crate) fn read(
        orbiter: &Installation,
        model: Result<Model, FileError>,
    ) -> Self {
        let model = model.unwrap_or_else(|error| {
            warn!("{error}");
            Model::default()
        });
        let picture = |name: &str| match orbiter.texture(name) {
            Ok(picture) => picture,
            Err(error) => {
                warn!("{error}");
                None
            }
        };
        let names = model.textures.iter().map(Option::as_deref);
        Self {
            pictures: names.map(|name| picture(name?)).collect(),
            model,
        }
    }
}

/// A group that is ready to be drawn.
type Part = (Handle<Mesh>, Handle<Coat>);

/// A mesh on its way from the disk to the graphics card.
enum Work {
    Reading(Task<Drawing>),
    Done(Vec<Part>),
}

/// All meshes that ships have asked for, by their names. A hundred equal ships have one.
#[derive(Resource, Default)]
struct Workshop(BTreeMap<String, Work>);
// ANCHOR_END: workshop

/// A ship that has no parts in the scene yet.
#[derive(Component)]
struct Bare;

// ANCHOR: dress
/// A group of a ship in the scene: the number of its mesh and its own.
#[derive(Component, Clone, Copy, Debug)]
struct Piece([usize; 2]);

/// Starts to read the meshes of new ships.
fn order(
    ships: Query<(Entity, &Shape), Changed<Shape>>,
    pictures: Option<Res<Pictures>>,
    mut workshop: ResMut<Workshop>,
    mut commands: Commands,
) {
    let Some(Pictures(orbiter)) = pictures.as_deref() else {
        return;
    };
    for (ship, shape) in &ships {
        commands.entity(ship).despawn_related::<Children>().insert((
            Bare,
            Transform::default(),
            Visibility::default(),
        ));
        for (name, _) in &shape.meshes {
            workshop.0.entry(name.clone()).or_insert_with(|| {
                let (orbiter, name) = (orbiter.clone(), name.clone());
                let read = async move {
                    Drawing::read(&orbiter, Model::load(&orbiter, &name))
                };
                Work::Reading(AsyncComputeTaskPool::get().spawn(read))
            });
        }
    }
}

/// What is needed to give a thing to the graphics card.
#[derive(SystemParam)]
pub(crate) struct Supplies<'w> {
    pub(crate) meshes: ResMut<'w, Assets<Mesh>>,
    pub(crate) images: ResMut<'w, Assets<Image>>,
    pub(crate) materials: ResMut<'w, Assets<Coat>>,
    pub(crate) airs: Res<'w, Airs>,
}

/// Gives what has been read to the graphics card.
fn finish(mut workshop: ResMut<Workshop>, supplies: Supplies) {
    let Supplies {
        mut meshes,
        mut images,
        mut materials,
        airs,
    } = supplies;
    for work in workshop.0.values_mut() {
        let Work::Reading(reading) = work else {
            continue;
        };
        let Some(Drawing { model, pictures }) = block_on(poll_once(reading)) else {
            continue;
        };
        let textures: Vec<_> = pictures
            .iter()
            .map(|picture| Some(Texture::new(picture.as_ref()?, &mut images)))
            .collect();
        let parts = model.groups.iter().map(|group| {
            let paint = group.material.and_then(|index| model.materials.get(index));
            let texture = group
                .texture
                .and_then(|index| textures.get(index)?.as_ref());
            (
                meshes.add(mesh(group)),
                materials.add(airs.before(material(paint, texture))),
            )
        });
        *work = Work::Done(parts.collect());
    }
}

/// Gives a ship its parts as soon as all its meshes are ready.
fn dress(
    ships: Query<(Entity, &Shape), With<Bare>>,
    workshop: Res<Workshop>,
    mut commands: Commands,
) {
    for (ship, shape) in &ships {
        let parts = shape
            .meshes
            .iter()
            .map(|(name, _)| match workshop.0.get(name) {
                Some(Work::Done(parts)) => Some(parts),
                _ => None,
            });
        let Some(meshes) = parts.collect::<Option<Vec<_>>>() else {
            continue;
        };
        commands
            .entity(ship)
            .remove::<Bare>()
            .with_children(|ship| {
                for (mesh, parts) in meshes.into_iter().enumerate() {
                    for (group, (shape, paint)) in parts.iter().enumerate() {
                        ship.spawn((
                            Piece([mesh, group]),
                            Mesh3d(shape.clone()),
                            MeshMaterial3d(paint.clone()),
                        ));
                    }
                }
            });
    }
}
// ANCHOR_END: dress

// ANCHOR: pose
/// Turns the ships.
fn turn(mut ships: Query<(&Attitude, &mut Transform)>) {
    for (attitude, mut transform) in &mut ships {
        transform.rotation = frame::rotation(attitude.0.attitude);
    }
}

/// What a system asks to find out whether the parts of a ship have to move.
type Moved = Or<(Changed<AnimationStates>, Changed<Children>)>;

/// Moves the parts of the ships.
fn pose(
    ships: Query<(&Shape, &AnimationStates, &Children), Moved>,
    mut pieces: Query<(&Piece, &mut Transform)>,
) {
    for (shape, states, children) in &ships {
        let changes = shape.animations.changes(&states.states());
        for &child in children {
            let Ok((Piece(piece), mut transform)) = pieces.get_mut(child) else {
                continue;
            };
            let (_, place) = shape.meshes[piece[0]];
            let change = shape.animations.of_group(&changes, *piece);
            *transform = frame::transform(DAffine3::from_translation(place) * change);
        }
    }
}
// ANCHOR_END: pose

// ANCHOR: hide
/// The meshes of a ship that are in sight, by their numbers, if these are not all.
#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct InSight(pub(crate) Option<Vec<usize>>);

/// What a system asks to find out whether a part appears or disappears.
type Appeared = Or<(Changed<Hidden>, Changed<InSight>, Changed<Children>)>;

/// Shows and hides the parts of the ships, such as the passengers in their seats.
fn hide(
    ships: Query<(Option<&Hidden>, &InSight, &Children), Appeared>,
    mut pieces: Query<(&Piece, &mut Visibility)>,
) {
    for (hidden, InSight(meshes), children) in &ships {
        for &child in children {
            let Ok((Piece(piece), mut visibility)) = pieces.get_mut(child) else {
                continue;
            };
            let is_away = hidden.is_some_and(|hidden| hidden.contains(*piece));
            let is_covered =
                meshes.as_ref().is_some_and(|all| !all.contains(&piece[0]));
            visibility.set_if_neq(if is_away || is_covered {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
        }
    }
}
// ANCHOR_END: hide

// ANCHOR: sunlight
/// The lamp for everything with one of Bevy's materials. The globes have their own light.
#[derive(Component)]
pub(crate) struct Sunlight;

/// For something that no camera sees, but that throws a shadow.
pub(crate) const SHADOWS_ONLY: RenderLayers = RenderLayers::layer(2);

/// Up to which distances the shadows are drawn, and how finely. In a cockpit, the first
/// piece of the shadows is much smaller.
pub(crate) fn shadows(in_cockpit: bool) -> CascadeShadowConfig {
    let [nearest, first] = if in_cockpit { [0.05, 3.0] } else { [1.0, 30.0] };
    let builder = CascadeShadowConfigBuilder {
        minimum_distance: nearest,
        first_cascade_far_bound: first,
        maximum_distance: 1000.0,
        ..default()
    };
    builder.build()
}

fn hang_lamp(mut commands: Commands) {
    commands.spawn((
        Sunlight,
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        shadows(false),
        RenderLayers::layer(0).union(&SHADOWS_ONLY),
        OfFlight,
    ));
}

/// Lets the Sun shine as it does at the place of the camera, from where the ships that
/// we can see are not far away.
fn shine(
    eye: Res<Eye>,
    bodies: Query<(&State, &Radius, Has<Orbits>), With<Celestial>>,
    daylights: Daylights,
    lamp: Single<(&mut DirectionalLight, &mut Transform), With<Sunlight>>,
    mut sky: ResMut<GlobalAmbientLight>,
) {
    let ball = |state: &State, radius: &Radius| Ball {
        position: state.position,
        radius: radius.0,
    };
    let star = bodies.iter().find(|(_, _, in_orbit)| !in_orbit);
    let Some(sun) = star.map(|(state, radius, _)| ball(state, radius)) else {
        return;
    };
    let others = bodies.iter().filter(|(_, _, in_orbit)| *in_orbit);
    let left: f64 = others
        .map(|(state, radius, _)| 1.0 - sun.covered_by(ball(state, radius), eye.0))
        .product();
    let to_sun = (sun.position - eye.0).normalize_or(DVec3::X);
    let daylight = daylights.at(eye.0, to_sun);
    let strength = illuminance(sun.position.distance(eye.0));

    let (mut light, mut transform) = lamp.into_inner();
    light.illuminance = (strength * left) as f32;
    light.color = color(daylight.ray);
    let away = frame::direction(-to_sun);
    transform.look_to(away, away.any_orthonormal_vector());
    // In air, the sky shines from above, and the ground sends back a part of what falls
    // on it. In space the sky is black. The part of the ground stays there, too, with 3
    // percent of the sunlight, so that somebody can see the dark side of a ship. (The
    // original has a setting for this, `AmbientLevel`, with 2 of 255 as its default.)
    let ground = 0.12 * (daylight.sky + daylight.ray * left * 0.5);
    sky.brightness = (strength / PI) as f32;
    sky.color = color((daylight.sky + ground) / 2.0);
}

fn color(light: DVec3) -> Color {
    let [red, green, blue] = light.as_vec3().to_array();
    Color::linear_rgb(red, green, blue)
}
// ANCHOR_END: sunlight

pub(crate) fn plugin(app: &mut App) {
    app.init_flight_resource::<Workshop>()
        .register_required_components::<Shape, InSight>()
        .add_systems(BeginFlight, hang_lamp)
        .add_systems(
            PostUpdate,
            (order, finish, dress, turn, pose, hide, shine)
                .chain()
                .in_set(Place)
                .before(crate::place_bodies),
        );
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues::Float32x3;
    use orbiter_core::mesh::Corner;

    use super::*;

    /// Whoever looks along z sees these corners clockwise, and in front of a surface that
    /// faces the viewer.
    #[test]
    fn the_front_stays_the_front() {
        let corners = [DVec3::ZERO, DVec3::Y, DVec3::X].map(|place| Corner {
            place,
            normal: -DVec3::Z,
            ..Corner::default()
        });
        let mesh = mesh(&MeshGroup {
            corners: corners.to_vec(),
            triangles: vec![[0, 1, 2]],
            ..MeshGroup::default()
        });
        let vectors = |attribute| match mesh.attribute(attribute) {
            Some(Float32x3(vectors)) => vectors.iter().map(|v| Vec3::from(*v)),
            _ => panic!("three numbers for every corner"),
        };
        let places: Vec<_> = vectors(Mesh::ATTRIBUTE_POSITION.id).collect();
        let order: Vec<_> = mesh.indices().expect("a triangle").iter().collect();
        let [a, b, c] = order[..] else {
            panic!("three corners");
        };
        // Bevy sees a triangle when this vector points to the camera.
        let front = (places[b] - places[a]).cross(places[c] - places[a]);
        assert!(
            vectors(Mesh::ATTRIBUTE_NORMAL.id).all(|normal| normal.dot(front) > 0.0)
        );
    }
}
