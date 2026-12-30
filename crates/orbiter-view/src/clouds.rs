//! Clouds in the scene: a layer around a planet, its shadow on the ground, and the
//! white of a flight through it.
//!
//! New: in the original this is the work of the graphics client.
//!
//! The layer is a ball that `clouds.wesl` finds for every point of the picture, without a
//! net of triangles. The ground asks the same map for its shadows (`cover.wesl`).

use std::sync::Arc;

use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, Face, RenderPipelineDescriptor, ShaderType,
    SpecializedMeshPipelineError, TextureDimension, TextureFormat, WgpuFeatures,
};
use bevy::render::renderer::RenderDevice;
use bevy::render::storage::ShaderBuffer;
use bevy::shader::{ShaderRef, load_shader_library};
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use orbiter_core::clouds::{CloudMap, Clouds, Shading};
use orbiter_core::config::Config;
use orbiter_core::files::{FileError, Installation};
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_sim::celestials::{Celestial, Radius, Rotation};
use orbiter_sim::session::OfFlight;
use orbiter_sim::{Clock, State};

use crate::air::Airs;
use crate::globes::{Light, Pictures, Shapes, Sunlight, image};
use crate::terrain::Shared;
use crate::{Eye, frame};

// ANCHOR: overcast
/// The clouds of a planet that have been read.
#[derive(Component, Clone, Debug)]
pub(crate) struct Overcast {
    clouds: Clouds,
    /// The radius of the planet.
    radius: f64,
    /// A small map, for questions of the program itself.
    map: Arc<CloudMap>,
    /// The large one, on the graphics card.
    pub(crate) picture: Handle<Image>,
}

/// The clouds over a place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cover {
    /// The part of the Sun that is behind clouds.
    pub sun: f64,
    /// The part of the sky above that is covered.
    pub sky: f64,
    /// How much light comes through a cloud.
    pub through: f64,
}

impl Cover {
    /// A clear sky.
    pub(crate) const NONE: Self = Self {
        sun: 0.0,
        sky: 0.0,
        through: 1.0,
    };
}

impl Overcast {
    /// How opaque the layer is above or below a place that is seen from the center of the
    /// planet, and how high above the middle of the layer the place is.
    pub(crate) fn around(&self, place: DVec3, turn: DQuat) -> [f64; 2] {
        let height = place.length() - self.radius - self.clouds.altitude;
        [self.map.opacity(turn * place), height]
    }

    /// The way from the axes of the simulation to those of the clouds.
    pub(crate) fn turn(&self, rotation: &Rotation, date: f64) -> DQuat {
        // Longitudes are counted from x to z, against a rotation around y.
        let lead = DQuat::from_rotation_y(self.clouds.lead(date));
        lead * rotation.0.attitude_at(date).inverse()
    }

    /// The clouds over a place, seen from the center of the planet. There are none over
    /// somebody above them.
    pub(crate) fn over(
        &self,
        place: DVec3,
        to_sun: DVec3,
        turn: DQuat,
    ) -> Option<Cover> {
        let Self { clouds, radius, .. } = self;
        (place.length() < *radius + clouds.altitude).then(|| {
            let opacity = |direction| {
                let crossing = clouds.crossing(*radius, place, direction);
                self.map.opacity(turn * crossing)
            };
            Cover {
                sun: opacity(to_sun),
                sky: opacity(place.normalize_or(DVec3::Y)),
                through: clouds.through,
            }
        })
    }
}
// ANCHOR_END: overcast

// ANCHOR: ceiling
/// The clouds of a planet for the graphics card. Lengths are in radii of the planet,
/// except for the two that say so.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub(crate) struct Ceiling {
    /// From the axes of the scene to those of the map.
    turn: Mat3,
    height: f32,
    /// How much light comes through a cloud, or −1 if there are no clouds.
    through: f32,
    /// The width of a pixel of the largest map.
    pixel: f32,
}

impl Ceiling {
    /// No clouds.
    pub(crate) const CLEAR: Self = Self {
        turn: Mat3::IDENTITY,
        height: 0.0,
        through: -1.0,
        pixel: 1.0,
    };

    pub(crate) fn new(overcast: &Overcast, rotation: &Rotation, date: f64) -> Self {
        let turn = overcast.turn(rotation, date);
        // `frame::direction` is its own way back.
        let axes = [DVec3::X, DVec3::Y, -DVec3::Z].map(|axis| (turn * axis).as_vec3());
        let columns = overcast.map.sizes.first().map_or(1, |map| map.columns);
        Self {
            turn: Mat3::from_cols_array_2d(&axes.map(|axis| axis.to_array())),
            height: (overcast.clouds.altitude / overcast.radius) as f32,
            through: overcast.clouds.through as f32,
            pixel: (std::f64::consts::TAU / (4 * columns) as f64) as f32,
        }
    }
}
// ANCHOR_END: ceiling

// ANCHOR: material
/// A layer of clouds.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct CloudMaterial {
    #[uniform(0)]
    layer: CloudLayer,
    /// How opaque they are.
    #[texture(1)]
    #[sampler(2)]
    map: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    colors: Handle<Image>,
    #[texture(5)]
    #[sampler(6)]
    grain: Handle<Image>,
    #[storage(100, read_only)]
    airs: Handle<ShaderBuffer>,
    #[texture(101, dimension = "2d_array")]
    rays: Handle<Image>,
    #[texture(102, dimension = "2d_array")]
    #[sampler(103)]
    glows: Handle<Image>,
}

/// Where the layer is, and the light on it. Lengths are in meters, except for those in
/// `light` and `ceiling`.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct CloudLayer {
    light: Light,
    ceiling: Ceiling,
    /// The center of the planet as seen from the camera.
    center: Vec3,
    radius: f32,
    /// The direction from the center to the camera, and the altitude of the camera.
    up: Vec3,
    altitude: f32,
}

impl Material for CloudMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://orbiter_view/clouds.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// In front of the shell of air, and behind everything else that can be seen through.
    fn depth_bias(&self) -> f32 {
        f32::MIN / 2.0
    }

    fn enable_shadows() -> bool {
        false
    }

    fn enable_prepass() -> bool {
        false
    }

    /// Only the far side of the ball is drawn, so that there is one also from inside.
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = Some(Face::Front);
        Ok(())
    }
}
// ANCHOR_END: material

// ANCHOR: read
/// The clouds of a planet while they are read in the background.
#[derive(Component)]
pub(crate) struct Gathering {
    task: Task<Option<(Clouds, CloudMap)>>,
    /// Whether the graphics card gets the blocks as they are.
    as_blocks: bool,
}

/// Looks for the clouds of every new body.
fn gather(
    mut commands: Commands,
    bodies: Query<(Entity, &Name, &Radius), Added<Celestial>>,
    pictures: Option<Res<Pictures>>,
    device: Option<Res<RenderDevice>>,
) {
    let Some(Pictures(orbiter)) = pictures.as_deref() else {
        return;
    };
    // Whether the graphics card knows blocks of the kind BC4.
    let as_blocks = device.as_deref().is_some_and(|device| {
        let features = device.features();
        features.contains(WgpuFeatures::TEXTURE_COMPRESSION_BC)
    });
    let limits = device.map(|device| device.limits());
    let limit = limits.map_or(8192, |limits| limits.max_texture_dimension_2d);
    // Without compression, the largest map would take 180 megabytes.
    let widest = limit.min(if as_blocks { 16_384 } else { 8192 }) as usize;
    for (entity, name, &Radius(radius)) in &bodies {
        let (orbiter, name) = (orbiter.clone(), name.to_string());
        let read = async move {
            read(&orbiter, &name, radius, widest).unwrap_or_else(|error| {
                warn!("{error}");
                None
            })
        };
        let task = AsyncComputeTaskPool::get().spawn(read);
        commands
            .entity(entity)
            .insert(Gathering { task, as_blocks });
    }
}

fn read(
    orbiter: &Installation,
    planet: &str,
    radius: f64,
    widest: usize,
) -> Result<Option<(Clouds, CloudMap)>, FileError> {
    let Ok(file) = orbiter.read(&format!("Config/{planet}.cfg")) else {
        return Ok(None);
    };
    let clouds = Clouds::from_config(&Config::parse(&file.text), radius);
    let Some(clouds) = clouds.map_err(|mistake| file.wrong(mistake))? else {
        return Ok(None);
    };
    let map = CloudMap::read(orbiter, planet, widest)?;
    Ok(map.map(|map| (clouds, map)))
}
// ANCHOR_END: read

// ANCHOR: send
/// A map for the graphics card: the blocks as they are, or unpacked if it does not know
/// them.
fn on_card(sizes: &[Shading], as_blocks: bool) -> Option<Image> {
    let largest = sizes.first()?;
    let mut image = Image::new_uninit(
        Extent3d {
            width: 4 * largest.columns as u32,
            height: 2 * largest.columns as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        if as_blocks {
            TextureFormat::Bc4RUnorm
        } else {
            TextureFormat::R8Unorm
        },
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = sizes.len() as u32;
    let bytes = sizes.iter().flat_map(|size| {
        if as_blocks {
            size.blocks.iter().flat_map(|block| block.0).collect()
        } else {
            size.unpack()
        }
    });
    image.data = Some(bytes.collect());
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        // East of the last pixel comes the first one.
        address_mode_u: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    Some(image)
}
// ANCHOR_END: send

/// The ball of clouds around a planet.
#[derive(Component)]
#[require(OfFlight)]
struct LayerOf(Entity);

/// Sends the clouds that have been read to the graphics card, and hangs them up.
fn hang(
    mut commands: Commands,
    mut bodies: Query<(Entity, &Radius, &mut Gathering)>,
    shapes: Res<Shapes>,
    shared: Res<Shared>,
    airs: Res<Airs>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<CloudMaterial>>,
) {
    for (entity, &Radius(radius), mut gathering) in &mut bodies {
        let as_blocks = gathering.as_blocks;
        let Some(read) = block_on(poll_once(&mut gathering.task)) else {
            continue;
        };
        commands.entity(entity).remove::<Gathering>();
        let Some((clouds, mut map)) = read else {
            continue;
        };
        let Some(picture) = on_card(&map.sizes, as_blocks) else {
            continue;
        };
        let picture = images.add(picture);
        let colors = map.colors.take();
        let colors = colors.map(|colors| images.add(image(&colors)));
        // The program itself needs no pixels that are smaller than ten kilometers.
        while map.sizes.len() > 1 && map.sizes[0].columns > 1024 {
            map.sizes.remove(0);
        }
        let Airs {
            airs, rays, glows, ..
        } = airs.clone();
        commands.spawn((
            LayerOf(entity),
            Name::new("Clouds"),
            Mesh3d(shapes.ball.clone()),
            MeshMaterial3d(materials.add(CloudMaterial {
                layer: CloudLayer::default(),
                map: picture.clone(),
                colors: colors.unwrap_or_else(|| shapes.white.clone()),
                grain: shared.grain.clone(),
                airs,
                rays,
                glows,
            })),
            NoFrustumCulling,
        ));
        commands.entity(entity).insert(Overcast {
            clouds,
            radius,
            map: Arc::new(map),
            picture,
        });
    }
}

// ANCHOR: drift
/// Places the clouds around the camera, and turns them.
fn drift(
    clock: Res<Clock>,
    eye: Res<Eye>,
    sunlight: Sunlight,
    planets: Query<(&State, &Radius, &Rotation, &Overcast)>,
    mut layers: Query<(&LayerOf, &mut Transform, &MeshMaterial3d<CloudMaterial>)>,
    mut materials: ResMut<Assets<CloudMaterial>>,
) {
    for (&LayerOf(planet), mut transform, material) in &mut layers {
        let Ok((state, &Radius(radius), rotation, overcast)) = planets.get(planet)
        else {
            continue;
        };
        let Some(mut material) = materials.get_mut(material) else {
            continue;
        };
        let away = eye.0 - state.position;
        let ceiling = Ceiling::new(overcast, rotation, clock.date());
        let layer = CloudLayer {
            light: sunlight
                .on(planet, false, Light::default())
                .unwrap_or_default(),
            ceiling,
            center: frame::direction(-away),
            radius: radius as f32,
            up: frame::direction(away.normalize_or(DVec3::Y)),
            altitude: (away.length() - radius) as f32,
        };
        // The net has corners, and the clouds have to be inside of it.
        const ROOM: f32 = 1.001;
        *transform = Transform::from_translation(layer.center)
            .with_scale(Vec3::splat(layer.radius * (1.0 + ceiling.height) * ROOM));
        material.layer = layer;
    }
}
// ANCHOR_END: drift

pub(crate) fn plugin(app: &mut App) {
    load_shader_library!(app, "cover.wesl");
    embedded_asset!(app, "clouds.wesl");
    app.add_plugins(MaterialPlugin::<CloudMaterial>::default())
        .add_systems(
            PostUpdate,
            (gather, hang, drift).chain().in_set(crate::Place),
        );
}
