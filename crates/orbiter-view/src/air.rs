//! The air of planets in the scene: the blue sky, the haze over the land, the glow
//! around a planet, and the light that arrives on the ground.
//!
//! New: in the original this is the work of the graphics client.
//!
//! The physics and the tables are in `orbiter_core::skylight`. The graphics card gets the
//! tables, and `air.wesl` adds up the light along the line of sight of every point. All
//! materials of this program ask it, so that everything is in the same air.

use std::f64::consts::PI;

use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::image::ImageSampler;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialPipeline, MaterialPipelineKey,
};
use bevy::prelude::*;
use bevy::render::render_resource::encase::StorageBuffer;
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, Face, RenderPipelineDescriptor, ShaderType,
    SpecializedMeshPipelineError, TextureDimension, TextureFormat,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::{ShaderRef, load_shader_library};
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on};
use half::f16;
use orbiter_core::constants::GRAVITATIONAL_CONSTANT;
use orbiter_core::glam::DVec3;
use orbiter_core::skylight::{Colors, Mixture, Sight, Sky, Spread, Table};
use orbiter_sim::air::Envelope;
use orbiter_sim::celestials::{Celestial, Mass, Radius, Rotation};
use orbiter_sim::session::{FlightResources, OfFlight};
use orbiter_sim::{Clock, State};

use crate::clouds::{Cover, Overcast};
use crate::globes::{Light, Shapes, Sunlight};
use crate::{Eye, frame, lamps};

// ANCHOR: air
/// `Part` of `orbiter_core::skylight` for the graphics card.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct Part {
    scattering: Vec3,
    /// The middle of a layer, or the height over which it thins out.
    middle: f32,
    extinction: Vec3,
    /// Half of the thickness of a layer, or 0.
    half: f32,
    forward: Vec3,
}

/// The air of a planet for the graphics card. Lengths are in meters.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct Air {
    /// The center of the planet as seen from the camera.
    center: Vec3,
    radius: f32,
    /// The direction from the center to the camera, and the altitude of the camera.
    up: Vec3,
    altitude: f32,
    /// The direction to the Sun, and how large it is, as an angle.
    to_sun: Vec3,
    sun_size: f32,
    /// The light of the Sun above the air, in lux.
    illuminance: f32,
    top: f32,
    parts: [Part; 3],
    /// What casts a shadow on this planet. Lengths are in its radii.
    sun: Vec4,
    shades: [Vec4; 4],
    mist: Mist,
}

impl Air {
    fn new(
        mixture: &Mixture,
        center: DVec3,
        eye: DVec3,
        light: &Light,
        mist: Mist,
    ) -> Self {
        let color = |color: Colors| color.as_vec3();
        let away = eye - center;
        let to_sun = light.sun.truncate();
        Self {
            center: frame::relative(center, eye),
            radius: mixture.radius as f32,
            up: frame::direction(away.normalize_or(DVec3::Y)),
            altitude: (away.length() - mixture.radius) as f32,
            to_sun: to_sun.normalize_or(Vec3::Y),
            sun_size: light.sun.w / to_sun.length().max(1.0),
            illuminance: light.illuminance,
            top: mixture.top as f32,
            parts: mixture.parts.map(|part| {
                let [middle, half] = match part.spread {
                    Spread::Thinning(height) => [height, 0.0],
                    Spread::Layer { middle, half } => [middle, half],
                };
                Part {
                    scattering: color(part.scattering),
                    middle: middle as f32,
                    extinction: color(part.extinction()),
                    half: half as f32,
                    forward: color(part.forward),
                }
            }),
            sun: light.sun,
            shades: light.shades,
            mist,
        }
    }
}
// ANCHOR_END: air

// ANCHOR: airs
/// What every material needs to show things through the air.
#[derive(Resource, Clone, Debug)]
pub struct Airs {
    pub(crate) airs: Handle<ShaderBuffer>,
    pub(crate) rays: Handle<Image>,
    pub(crate) glows: Handle<Image>,
    /// The lights of ships.
    pub(crate) beams: Handle<ShaderBuffer>,
}

impl FromWorld for Airs {
    /// The pictures come later. Until then nothing that needs them is drawn.
    fn from_world(world: &mut World) -> Self {
        let images = world.resource::<Assets<Image>>();
        let [rays, glows] = [(); 2].map(|()| images.reserve_handle());
        let mut buffers = world.resource_mut::<Assets<ShaderBuffer>>();
        Self {
            airs: buffers.add(buffer(&[Air::default()])),
            rays,
            glows,
            beams: buffers.add(lamps::darkness()),
        }
    }
}

/// The bytes for the graphics card, which wants at least one element.
fn buffer(airs: &[Air]) -> ShaderBuffer {
    let mut bytes = StorageBuffer::new(Vec::<u8>::new());
    if let Err(error) = bytes.write(airs) {
        error!("{error}");
    }
    ShaderBuffer::new(bytes.into_inner(), RenderAssetUsages::RENDER_WORLD)
}

/// Tables of the same size as the layers of one picture.
fn picture(tables: &[&Table]) -> Image {
    let [width, height] = tables.first().map_or([1, 1], |table| table.size);
    let numbers = tables.iter().flat_map(|table| &table.entries);
    let numbers = numbers.flat_map(|color| [color.x, color.y, color.z, 1.0]);
    let data: Vec<u8> = numbers
        .flat_map(|number| f16::from_f64(number).to_le_bytes())
        .collect();
    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: tables.len() as u32,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}
// ANCHOR_END: airs

// ANCHOR: mix
/// The planets with air, in the order in which the graphics card has them.
#[derive(Resource, Default)]
pub struct Skies(Vec<(Entity, Sky)>);

/// Tables that are being computed.
#[derive(Resource, Default)]
struct Mixing(Vec<(Entity, Task<Sky>)>);

/// Starts to compute the tables when a system of planets arrives.
fn mix(
    arrivals: Query<(), Added<Celestial>>,
    bodies: Query<(Entity, &Name, &Mass, &Radius, &Envelope)>,
    mut mixing: ResMut<Mixing>,
    mut commands: Commands,
    airs: Res<Airs>,
    mut images: ResMut<Assets<Image>>,
) {
    if arrivals.is_empty() {
        return;
    }
    let mixtures = bodies
        .iter()
        .filter_map(|(entity, name, mass, radius, air)| {
            let gravity = GRAVITATIONAL_CONSTANT * mass.0 / radius.0.powi(2);
            Some((entity, Mixture::of(name, &air.0, radius.0, gravity)?))
        });
    let pool = AsyncComputeTaskPool::get();
    mixing.0 = mixtures
        .map(|(entity, mixture)| (entity, pool.spawn(async move { Sky::new(mixture) })))
        .collect();
    if mixing.0.is_empty() {
        commands.insert_resource(Skies::default());
        for picture_of in [&airs.rays, &airs.glows] {
            // Two layers, because a picture with one is not a stack of pictures.
            let nothing = Table {
                size: [2, 2],
                entries: vec![DVec3::ONE; 4],
            };
            if let Err(error) = images.insert(picture_of, picture(&[&nothing; 2])) {
                error!("{error}");
            }
        }
    }
}

/// Sends the tables to the graphics card, and hangs a shell around every planet with air.
fn serve(
    mut mixing: ResMut<Mixing>,
    mut skies: ResMut<Skies>,
    airs: Res<Airs>,
    shapes: Res<Shapes>,
    mut images: ResMut<Assets<Image>>,
    mut shells: ResMut<Assets<ShellMaterial>>,
    mut commands: Commands,
) {
    if mixing.0.is_empty() || mixing.0.iter().any(|(_, task)| !task.is_finished()) {
        return;
    }
    let ready = std::mem::take(&mut mixing.0).into_iter();
    skies.0 = ready
        .map(|(entity, task)| (entity, block_on(task)))
        .collect();
    let skies = || skies.0.iter().map(|(_, sky)| sky);
    let mut rays: Vec<_> = skies().map(|sky| &sky.rays).collect();
    if let [only] = rays[..] {
        rays.push(only);
    }
    let glows: Vec<_> = skies().flat_map(|sky| [&sky.echoes, &sky.domes]).collect();
    for (handle, tables) in [(&airs.rays, rays), (&airs.glows, glows)] {
        if let Err(error) = images.insert(handle, picture(&tables)) {
            error!("{error}");
        }
    }
    for index in 0..skies().count() as u32 {
        let Airs {
            airs, rays, glows, ..
        } = airs.clone();
        commands.spawn((
            Shell(index as usize),
            Name::new("Air"),
            Mesh3d(shapes.ball.clone()),
            MeshMaterial3d(shells.add(ShellMaterial {
                index,
                airs,
                rays,
                glows,
            })),
            NoFrustumCulling,
            OfFlight,
        ));
    }
}
// ANCHOR_END: mix

impl Skies {
    /// Whether the tables of no planet are there yet.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

// ANCHOR: shell
/// The far side of a ball around the air of a planet: the number of the planet in
/// [`Skies`].
#[derive(Component)]
struct Shell(usize);

/// Everything between the camera and space.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct ShellMaterial {
    #[uniform(0)]
    index: u32,
    #[storage(100, read_only)]
    airs: Handle<ShaderBuffer>,
    #[texture(101, dimension = "2d_array")]
    rays: Handle<Image>,
    #[texture(102, dimension = "2d_array")]
    #[sampler(103)]
    glows: Handle<Image>,
}

impl Material for ShellMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://orbiter_view/shell.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }

    /// Behind everything else that can be seen through.
    fn depth_bias(&self) -> f32 {
        f32::MIN
    }

    fn enable_shadows() -> bool {
        false
    }

    fn enable_prepass() -> bool {
        false
    }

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
// ANCHOR_END: shell

// ANCHOR: in_air
/// One of Bevy's materials with the air in front of it: that of ships and buildings.
pub type Coat = ExtendedMaterial<StandardMaterial, InAir>;

/// The air in front of a surface, and the lights of ships.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct InAir {
    #[storage(100, read_only)]
    airs: Handle<ShaderBuffer>,
    #[texture(101, dimension = "2d_array")]
    rays: Handle<Image>,
    #[texture(102, dimension = "2d_array")]
    #[sampler(103)]
    glows: Handle<Image>,
    #[storage(104, read_only)]
    beams: Handle<ShaderBuffer>,
}

impl MaterialExtension for InAir {
    fn fragment_shader() -> ShaderRef {
        "embedded://orbiter_view/in_air.wesl".into()
    }
}

impl Airs {
    /// Puts the air in front of a material.
    pub(crate) fn before(&self, base: StandardMaterial) -> Coat {
        let Self {
            airs,
            rays,
            glows,
            beams,
        } = self.clone();
        Coat {
            base,
            extension: InAir {
                airs,
                rays,
                glows,
                beams,
            },
        }
    }
}
// ANCHOR_END: in_air

// ANCHOR: breathe
/// Tells the graphics card in every frame where the planets with air are.
fn breathe(
    eye: Res<Eye>,
    sunlight: Sunlight,
    daylights: Daylights,
    mut shells: Query<(&Shell, &mut Transform)>,
    airs: Res<Airs>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    let list = daylights.skies.0.iter().filter_map(|(planet, sky)| {
        let light = sunlight.on(*planet, false, Light::default())?;
        let center = daylights.states.get(*planet).ok()?.position;
        let mist = daylights.mist(*planet, eye.0, sunlight.direction(eye.0)?);
        Some(Air::new(&sky.mixture, center, eye.0, &light, mist))
    });
    let mut list: Vec<_> = list.collect();
    for (&Shell(index), mut transform) in &mut shells {
        if let Some(air) = list.get(index) {
            *transform = Transform::from_translation(air.center)
                .with_scale(Vec3::splat(air.radius + air.top));
        }
    }
    // Without any air, that of the flight before must not stay there.
    if list.is_empty() {
        list.push(Air::default());
    }
    if let Some(mut airs) = buffers.get_mut(&airs.airs) {
        *airs = buffer(&list);
    }
}
// ANCHOR_END: breathe

// ANCHOR: daylight
impl Skies {
    /// The number of a planet on the graphics card, or −1 if it has no air.
    pub(crate) fn index(&self, planet: Entity) -> i32 {
        let index = self.0.iter().position(|(entity, _)| *entity == planet);
        index.map_or(-1, |index| index as i32)
    }

    /// The air of a planet.
    pub(crate) fn of(&self, planet: Entity) -> Option<&Sky> {
        let sky = self.0.iter().find(|(entity, _)| *entity == planet);
        sky.map(|(_, sky)| sky)
    }
}

/// The light that arrives at a place through the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Daylight {
    /// The part that is left of the Sun's light. Shadows are not in it.
    pub ray: Colors,
    /// The light of the sky on level ground, for a Sun that gives one lux.
    pub sky: Colors,
    /// The vertical, if there is air.
    pub up: DVec3,
    /// How deep in the air the place is: 1 on the ground, and 0 in space.
    pub depth: f64,
}

/// Asks the air of all planets for the light at a place.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Daylights<'w, 's> {
    clock: Res<'w, Clock>,
    skies: Res<'w, Skies>,
    states: Query<'w, 's, &'static State, With<Celestial>>,
    clouds: Query<'w, 's, (&'static Overcast, &'static Rotation)>,
}

impl Daylights<'_, '_> {
    /// The light at a place when the Sun is in this direction.
    pub(crate) fn at(&self, place: DVec3, to_sun: DVec3) -> Daylight {
        let space = Daylight {
            ray: DVec3::ONE,
            sky: DVec3::ZERO,
            up: DVec3::ZERO,
            depth: 0.0,
        };
        self.skies.0.iter().fold(space, |light, (planet, sky)| {
            let Ok(state) = self.states.get(*planet) else {
                return light;
            };
            let Mixture { radius, top, .. } = sky.mixture;
            let away = place - state.position;
            let up = away.normalize_or(DVec3::Y);
            let sun = Sight {
                altitude: away.length() - radius,
                up: up.dot(to_sun),
            };
            if sun.altitude < top {
                let [direct, dome] = sky.daylight(sun);
                let cover = self.clouds.get(*planet).ok();
                let cover = cover.and_then(|(overcast, rotation)| {
                    let turn = overcast.turn(rotation, self.clock.date());
                    overcast.over(away, to_sun, turn)
                });
                let cover = cover.unwrap_or(Cover::NONE);
                // What a cloud takes away from the Sun arrives from the whole sky, as
                // far as it comes through.
                let gray = (direct + dome) * cover.through;
                return Daylight {
                    ray: light.ray * sky.thinned(sun) * (1.0 - cover.sun),
                    sky: light.sky + dome.lerp(gray, cover.sky),
                    up,
                    depth: light.depth.max((-sun.altitude / 20e3).exp().min(1.0)),
                };
            }
            // From space the Sun can shine through the edge of the air.
            let [way, _] = sun
                .crossings(top, radius)
                .filter(|[way, _]| *way > 0.0)
                .unwrap_or_default();
            if way == 0.0 {
                return light;
            }
            let up = (way + away.dot(to_sun)) / (radius + top);
            let edge = Sight { altitude: top, up };
            Daylight {
                ray: light.ray * sky.thinned(edge),
                ..light
            }
        })
    }
}
// ANCHOR_END: daylight

// ANCHOR: mist
/// The white around a camera that is inside a cloud, for the graphics card.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct Mist {
    /// Its light, for a Sun that gives one lux.
    light: Vec3,
    /// The part of the light that it takes away on a meter.
    dense: f32,
    /// The altitudes between which it is.
    bottom: f32,
    top: f32,
}

impl Daylights<'_, '_> {
    /// The mist around an eye.
    fn mist(&self, planet: Entity, eye: DVec3, to_sun: DVec3) -> Mist {
        /// Half of the thickness of the clouds, in meters.
        const HALF: f64 = 300.0;
        /// How far one sees in the middle of the densest cloud, in meters.
        const SIGHT: f64 = 60.0;
        let inside = || {
            let away = eye - self.states.get(planet).ok()?.position;
            let (overcast, rotation) = self.clouds.get(planet).ok()?;
            let turn = overcast.turn(rotation, self.clock.date());
            let [opacity, height] = overcast.around(away, turn);
            let deep = 1.0 - height.abs() / HALF;
            (deep > 0.0).then_some((opacity * deep, away.length() - height))
        };
        let Some((dense, middle)) = inside() else {
            return Mist::default();
        };
        let Daylight { ray, sky, up, .. } = self.at(eye, to_sun);
        let falling = ray * up.dot(to_sun).max(0.0) + sky;
        let radius = self.skies.of(planet).map_or(0.0, |sky| sky.mixture.radius);
        Mist {
            light: (0.6 / PI * falling).as_vec3(),
            dense: (dense / SIGHT) as f32,
            bottom: (middle - HALF - radius) as f32,
            top: (middle + HALF - radius) as f32,
        }
    }
}
// ANCHOR_END: mist

pub(crate) fn plugin(app: &mut App) {
    // What other shaders import has to be there before them.
    load_shader_library!(app, "air.wesl");
    load_shader_library!(app, "eclipse.wesl");
    embedded_asset!(app, "shell.wesl");
    embedded_asset!(app, "in_air.wesl");
    app.init_resource::<Airs>()
        .init_flight_resource::<Skies>()
        .init_flight_resource::<Mixing>()
        .add_plugins((
            MaterialPlugin::<ShellMaterial>::default(),
            MaterialPlugin::<Coat>::default(),
        ))
        .add_systems(
            PostUpdate,
            (mix, serve, breathe).chain().in_set(crate::Place),
        );
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::render::storage::ShaderBufferData;
    use orbiter_core::constants::MJD_J2000;
    use orbiter_core::time::SimClock;

    use super::*;

    #[test]
    fn a_flight_without_air_forgets_the_air_of_the_last_one() {
        let mut world = World::new();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<Assets<ShaderBuffer>>();
        world.init_resource::<Airs>();
        world.init_resource::<Skies>();
        world.insert_resource(Clock(SimClock::new(MJD_J2000)));
        world.init_resource::<Eye>();
        let Airs { airs, .. } = world.resource::<Airs>().clone();
        let size = |world: &World| {
            let buffers = world.resource::<Assets<ShaderBuffer>>();
            match buffers.get(&airs).expect("a buffer").data {
                ShaderBufferData::Initialized { buffer_size, .. } => buffer_size,
                ShaderBufferData::Uninitialized(size) => size,
            }
        };
        let nothing = size(&world);
        let mut buffers = world.resource_mut::<Assets<ShaderBuffer>>();
        let old = buffer(&[Air::default(); 3]);
        *buffers.get_mut(&airs).expect("a buffer") = old;
        assert_ne!(size(&world), nothing);
        world.run_system_once(breathe).expect("everything it needs");
        assert_eq!(size(&world), nothing);
    }
}
