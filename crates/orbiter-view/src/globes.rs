//! The Sun, planets, moons and rings as balls and disks in the scene.
//!
//! New: in the original this is the work of the graphics client.
//!
//! The balls have their true size. The Sun lights each of them from its own direction and
//! with its own strength, which no lamp of Bevy does: a lamp that shines everywhere has one
//! direction.

use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::ecs::query::QueryData;
use bevy::image::{
    ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor,
};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat,
};
use bevy::shader::ShaderRef;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::looks::{Looks, Rings};
use orbiter_core::pictures::Picture;
use orbiter_core::sunlight::{Ball, illuminance};
use orbiter_sim::celestials::{Celestial, Orbits, Radius, Rotation};
use orbiter_sim::{Clock, State};

use crate::frame;

// ANCHOR: material
/// How many balls can cast a shadow on another one at the same time. Jupiter has four large
/// moons.
const SHADES: usize = 4;

/// The surface of a globe or of rings.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct GlobeMaterial {
    #[uniform(0)]
    light: Light,
    #[texture(1)]
    #[sampler(2)]
    map: Handle<Image>,
    alpha_mode: AlphaMode,
}

/// Everything about the light on one body. Lengths are in its radii, seen from its center.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct Light {
    /// The place of the Sun, and its radius.
    sun: Vec4,
    /// The places and radii of the balls that cast a shadow. A radius of 0 is no ball.
    shades: [Vec4; SHADES],
    /// The color, which is multiplied with that of the map.
    color: Vec3,
    /// The light on a surface that faces the Sun, in lux.
    illuminance: f32,
    /// The axis of rings.
    axis: Vec3,
    /// The light that the body sends out itself, in candela per square meter.
    glow: f32,
    /// The outer and the inner edge of rings. For a globe both are 1.
    edges: Vec2,
}

impl Material for GlobeMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://orbiter_view/globe.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        self.alpha_mode
    }

    /// Shadows are computed, not drawn.
    fn enable_shadows() -> bool {
        false
    }

    fn enable_prepass() -> bool {
        false
    }
}
// ANCHOR_END: material

// ANCHOR: mesh
/// A ball with the radius 1, in the frame of the scene. Its picture goes around it as on a
/// globe, from 180 degrees west to 180 degrees east and from the north pole to the south.
fn ball(columns: u32, rows: u32) -> Mesh {
    let part = |index: u32, count: u32| f64::from(index) / f64::from(count);
    let corners =
        (0..=rows).flat_map(|row| (0..=columns).map(move |column| (column, row)));
    let (places, pictures): (Vec<Vec3>, Vec<Vec2>) = corners
        .map(|(column, row)| {
            let [u, v] = [part(column, columns), part(row, rows)];
            let place = Place {
                longitude: (360.0 * u - 180.0).to_radians(),
                latitude: (90.0 - 180.0 * v).to_radians(),
                radius: 1.0,
            };
            (
                frame::direction(place.into()),
                Vec2::new(u as f32, v as f32),
            )
        })
        .unzip();
    let around = columns + 1;
    let triangles = (0..rows).flat_map(|row| {
        (0..columns).flat_map(move |column| {
            let [a, b] = [row, row + 1].map(|row| row * around + column);
            [a, b, a + 1, a + 1, b, b + 1]
        })
    });
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    // The vertical of a ball with radius 1 is the place itself.
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, places.clone())
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, pictures)
    .with_inserted_indices(Indices::U32(triangles.collect()))
}
// ANCHOR_END: mesh

/// A flat ring around the equator of a ball with radius 1, to be seen from both sides.
fn disk(rings: &Rings, columns: u32) -> Mesh {
    let corners = (0..=columns).flat_map(|column| {
        let longitude = std::f64::consts::TAU * f64::from(column) / f64::from(columns);
        [(rings.outer, 0.0), (rings.inner, 1.0)].map(|(radius, v)| {
            let direction = frame::direction(DVec3::from(Place {
                longitude,
                latitude: 0.0,
                radius: 1.0,
            }));
            (direction, (direction * radius as f32, Vec2::new(0.5, v)))
        })
    });
    let (directions, corners): (Vec<Vec3>, Vec<_>) = corners.unzip();
    let (places, pictures): (Vec<Vec3>, Vec<Vec2>) = corners.into_iter().unzip();
    let triangles = (0..columns).flat_map(|column| {
        let [a, b, c, d] = [0, 1, 2, 3].map(|corner| 2 * column + corner);
        [a, b, c, c, b, d, a, c, b, c, d, b]
    });
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    // Not the vertical but the direction from the center, as for a ball. The shader finds
    // the place with it.
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, directions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, pictures)
    .with_inserted_indices(Indices::U32(triangles.collect()))
}

// ANCHOR: image
/// A picture for the graphics card, with smaller copies of itself for the distance.
pub(crate) fn image(picture: &Picture) -> Image {
    let sizes = std::iter::successors(Some(picture.clone()), |picture| {
        (picture.width.max(picture.height) > 1).then(|| picture.halved())
    });
    let sizes: Vec<_> = sizes.collect();
    let mut image = Image::new_uninit(
        Extent3d {
            width: picture.width as u32,
            height: picture.height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = sizes.len() as u32;
    image.data = Some(
        sizes
            .iter()
            .flat_map(|picture| picture.pixels.as_flattened())
            .copied()
            .collect(),
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        // The left edge of a map continues at the right one.
        address_mode_u: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 16,
        ..default()
    });
    image
}
// ANCHOR_END: image

/// The folder with the pictures. Without it all bodies are plain.
#[derive(Resource, Clone, Debug)]
pub struct Pictures(pub Installation);

/// What all globes share.
#[derive(Resource)]
struct Shapes {
    ball: Handle<Mesh>,
    white: Handle<Image>,
}

impl FromWorld for Shapes {
    fn from_world(world: &mut World) -> Self {
        let white = Picture {
            width: 1,
            height: 1,
            pixels: vec![[255; 4]],
        };
        Self {
            ball: world.resource_mut::<Assets<Mesh>>().add(ball(256, 128)),
            white: world.resource_mut::<Assets<Image>>().add(image(&white)),
        }
    }
}

// ANCHOR: dress
/// The looks of a body while they are read in the background.
#[derive(Component)]
struct Reading(Task<Looks>);

/// Gives every new body a white ball, and starts to read what belongs on it.
fn dress(
    mut commands: Commands,
    bodies: Query<(Entity, &Name), Added<Celestial>>,
    pictures: Option<Res<Pictures>>,
    shapes: Res<Shapes>,
    mut materials: ResMut<Assets<GlobeMaterial>>,
) {
    for (entity, name) in &bodies {
        let material = materials.add(GlobeMaterial {
            light: Light {
                color: Vec3::ONE,
                edges: Vec2::ONE,
                ..default()
            },
            map: shapes.white.clone(),
            alpha_mode: AlphaMode::Opaque,
        });
        commands
            .entity(entity)
            .insert((Mesh3d(shapes.ball.clone()), MeshMaterial3d(material)));
        if let Some(Pictures(orbiter)) = pictures.as_deref().cloned() {
            let name = name.to_string();
            let reading = AsyncComputeTaskPool::get().spawn(async move {
                Looks::read(&orbiter, &name).unwrap_or_else(|error| {
                    warn!("{error}");
                    Looks::default()
                })
            });
            commands.entity(entity).insert(Reading(reading));
        }
    }
}

/// Puts the color, the map and the rings on a body as soon as they have been read.
fn wear(
    mut commands: Commands,
    mut bodies: Query<(Entity, &mut Reading, &MeshMaterial3d<GlobeMaterial>)>,
    mut materials: ResMut<Assets<GlobeMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for (entity, mut reading, material) in &mut bodies {
        let Some(looks) = block_on(poll_once(&mut reading.0)) else {
            continue;
        };
        commands.entity(entity).remove::<Reading>();
        if let Some(mut material) = materials.get_mut(material) {
            match (&looks.map, looks.color) {
                (Some(map), _) => material.map = images.add(image(map)),
                (None, Some(color)) => {
                    material.light.color = Vec3::from(color.map(|part| part as f32));
                }
                (None, None) => {}
            }
        }
        if let Some(rings) = looks.rings {
            let bands = Picture {
                width: 1,
                height: rings.bands.len(),
                pixels: rings.bands.clone(),
            };
            let material = GlobeMaterial {
                light: Light {
                    color: Vec3::ONE,
                    edges: Vec2::new(rings.outer as f32, rings.inner as f32),
                    ..default()
                },
                map: images.add(image(&bands)),
                alpha_mode: AlphaMode::Blend,
            };
            commands.entity(entity).with_child((
                RingsOf(entity),
                Mesh3d(meshes.add(disk(&rings, 512))),
                MeshMaterial3d(materials.add(material)),
            ));
        }
    }
}

/// Rings, and the planet around which they are.
#[derive(Component)]
struct RingsOf(Entity);
// ANCHOR_END: dress

// ANCHOR: turn
/// Gives the balls their size, and turns them as the bodies turn.
fn turn(clock: Res<Clock>, mut bodies: Query<(&Radius, &Rotation, &mut Transform)>) {
    for (radius, spin, mut transform) in &mut bodies {
        transform.scale = Vec3::splat(radius.0 as f32);
        transform.rotation = frame::rotation(spin.0.attitude_at(clock.date()));
    }
}
// ANCHOR_END: turn

// ANCHOR: shine
/// How bright the disk of the Sun is, in candela per square meter.
const SUN_LUMINANCE: f32 = 1.9e9;

/// A body in the light.
#[derive(QueryData)]
struct Lit {
    entity: Entity,
    state: &'static State,
    radius: &'static Radius,
    rotation: &'static Rotation,
    in_orbit: Has<Orbits>,
}

impl LitItem<'_, '_> {
    fn ball(&self) -> Ball {
        Ball {
            position: self.state.position,
            radius: self.radius.0,
        }
    }
}

/// Computes the light on every surface.
fn shine(
    clock: Res<Clock>,
    bodies: Query<Lit, With<Celestial>>,
    surfaces: Query<(Entity, &MeshMaterial3d<GlobeMaterial>, Option<&RingsOf>)>,
    mut materials: ResMut<Assets<GlobeMaterial>>,
) {
    // Only the star goes around nothing.
    let Some(star) = bodies.iter().find(|body| !body.in_orbit) else {
        return;
    };
    let sun = star.ball();
    let others = bodies.iter().filter(|body| body.in_orbit);
    let balls: Vec<_> = others.map(|body| (body.entity, body.ball())).collect();

    for (surface, material, rings) in &surfaces {
        let Ok(body) = bodies.get(rings.map_or(surface, |rings| rings.0)) else {
            continue;
        };
        let Some(mut material) = materials.get_mut(material) else {
            continue;
        };
        if body.entity == star.entity {
            material.light.glow = SUN_LUMINANCE;
            continue;
        }
        let wall = body.ball();
        // Relative to the body, in its radii.
        let seen = |ball: Ball| {
            let place = frame::direction((ball.position - wall.position) / wall.radius);
            place.extend((ball.radius / wall.radius) as f32)
        };
        // Its rings are in the shadow of the body itself.
        let shades = balls.iter().filter(|(other, ball)| {
            if *other == body.entity {
                rings.is_some()
            } else {
                ball.shades(wall, sun)
            }
        });
        let mut shades = shades.map(|(_, ball)| seen(*ball));
        let light = &mut material.light;
        light.shades = std::array::from_fn(|_| shades.next().unwrap_or(Vec4::ZERO));
        light.sun = seen(sun);
        light.illuminance = illuminance(sun.position.distance(wall.position)) as f32;
        light.axis =
            frame::direction(body.rotation.0.attitude_at(clock.date()) * DVec3::Y);
    }
}
// ANCHOR_END: shine

pub(crate) fn plugin(app: &mut App) {
    embedded_asset!(app, "globe.wesl");
    app.add_plugins(MaterialPlugin::<GlobeMaterial>::default())
        .init_resource::<Shapes>()
        .add_systems(
            PostUpdate,
            (dress, wear, turn, shine).chain().in_set(crate::Place),
        );
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues;

    use super::*;

    fn places(mesh: &Mesh) -> &[[f32; 3]] {
        match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(places)) => places,
            _ => panic!("a mesh has positions"),
        }
    }

    /// Bevy leaves out triangles that are seen from behind.
    #[test]
    fn a_ball_is_seen_from_outside() {
        let ball = ball(16, 8);
        let places = places(&ball);
        let corners: Vec<_> = ball.indices().expect("triangles").iter().collect();
        let mut triangles = 0;
        for triangle in corners.as_chunks::<3>().0 {
            let [a, b, c] = triangle.map(|corner| Vec3::from(places[corner]));
            let outward = (b - a).cross(c - a);
            // At the poles two corners are the same.
            if outward.length() > 1e-6 {
                assert!(outward.dot(a + b + c) > 0.0);
                triangles += 1;
            }
        }
        assert_eq!(triangles, 16 * 2 * 8 - 2 * 16);
    }

    #[test]
    fn east_is_to_the_right_on_the_map() {
        let ball = ball(4, 2);
        // The row of the equator: 180 degrees west, 90 west, 0, 90 east.
        let equator: Vec<_> =
            places(&ball)[5..9].iter().map(|p| Vec3::from(*p)).collect();
        let expected = [Vec3::NEG_X, Vec3::Z, Vec3::X, Vec3::NEG_Z];
        for (place, expected) in equator.into_iter().zip(expected) {
            assert!((place - expected).length() < 1e-6, "{place}");
        }
    }

    #[test]
    fn a_picture_brings_its_smaller_copies() {
        let picture = Picture {
            width: 8,
            height: 4,
            pixels: vec![[10, 20, 30, 255]; 32],
        };
        let image = image(&picture);
        assert_eq!(image.texture_descriptor.mip_level_count, 4);
        let pixels = 32 + 8 + 2 + 1;
        assert_eq!(image.data.map(|data| data.len()), Some(4 * pixels));
    }
}
