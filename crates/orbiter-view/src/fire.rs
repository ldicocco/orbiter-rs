//! Fire and smoke in the scene: flames behind engines, the puffs behind them, and the glow
//! around a ship that comes back from space.
//!
//! New: in the original this is the work of the graphics client.
//!
//! What a puff does and how strong a flame is stands in `orbiter_core::exhaust`. Here are
//! the lives of the puffs, which the simulation knows nothing about, and two meshes that
//! are made anew for every picture: one for all puffs, and one for everything that glows.

use std::collections::BTreeMap;

use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::ecs::query::QueryData;
use bevy::ecs::system::SystemParam;
use bevy::mesh::{
    Indices, MeshVertexAttribute, MeshVertexBufferLayoutRef, PrimitiveTopology,
    VertexFormat,
};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use orbiter_core::dice::Dice;
use orbiter_core::exhaust::{Plasma, Plume, Puffs, Trail, friction, spread_out};
use orbiter_core::glam::DVec3;
use orbiter_core::lamps;
use orbiter_sim::air::Nearby;
use orbiter_sim::celestials::{Celestial, Orbits, Rotation};
use orbiter_sim::lamps::Lamps;
use orbiter_sim::pods::Swivel;
use orbiter_sim::ramjets::Breathing;
use orbiter_sim::session::{BeginFlight, FlightResources, OfFlight};
use orbiter_sim::turning::Attitude;
use orbiter_sim::vessels::{Fire, Hull, Throttle};
use orbiter_sim::{Clock, State};

use crate::air::{Airs, Daylight, Daylights};
use crate::globes::Sunlight;
use crate::terrain::Shared;
use crate::{Eye, frame};

// ANCHOR: puff
/// A puff on its way. The simulation does not know it.
#[derive(Clone, Copy, Debug)]
struct Puff {
    kind: Puffs,
    /// How many others are around it.
    trail: Trail,
    /// How opaque the whole trail is at its beginning.
    opacity: f64,
    /// The planet whose air stops it.
    planet: Entity,
    /// When it left the engine, in seconds of the clock.
    born: f64,
    /// Where that was, in the axes that turn with the planet.
    place: DVec3,
    /// Its velocity against the air at this moment, in the same axes.
    velocity: DVec3,
    /// The way down to the ground.
    room: f64,
    /// Where it goes on the ground.
    aside: DVec3,
    /// The light at its place.
    light: Daylight,
    /// A number that makes it look different from the others.
    looks: f64,
}

// ANCHOR: place
impl Puff {
    /// Where it is now, in the axes of the planet, and its height above the ground.
    fn place(&self, age: f64) -> (DVec3, f64) {
        let up = self.up();
        let drift = self.kind.drift(self.velocity, age);
        // It lies on the ground, and is not half in it.
        let room = self.room - 0.3 * self.kind.diameter(age);
        let drift = spread_out(drift, up, room.max(0.0), self.aside);
        (self.place + drift, self.room + drift.dot(up))
    }

    /// The vertical where it began.
    fn up(&self) -> DVec3 {
        self.place.normalize_or(DVec3::Y)
    }

    /// How opaque it is now, by itself.
    fn opacity(&self, age: f64) -> f64 {
        let opacity = self.opacity * self.kind.fade(age);
        self.trail.share(opacity, self.kind.diameter(age))
    }
}
// ANCHOR_END: place

/// All puffs, and what blows them.
#[derive(Resource, Default)]
struct Smoke {
    puffs: Vec<Puff>,
    /// When the next puff of every jet of every ship begins.
    due: BTreeMap<(Entity, usize), f64>,
    dice: Dice,
}
// ANCHOR_END: puff

// ANCHOR: jets
/// A ship as the fire sees it.
#[derive(QueryData)]
struct Burning {
    entity: Entity,
    state: &'static State,
    attitude: &'static Attitude,
    nearby: &'static Nearby,
    orbits: &'static Orbits,
    hull: &'static Hull,
    fire: &'static Fire,
    lamps: &'static Lamps,
}

impl BurningItem<'_, '_> {
    /// The density of the air around it, and its speed through this air.
    fn stream(&self) -> [f64; 2] {
        self.nearby.0.as_ref().map_or([0.0; 2], |around| {
            [around.stream.density, around.stream.velocity.length()]
        })
    }

    /// Everything from which puffs come: their kind, their opacity, their place and their
    /// direction in the axes of the ship.
    fn jets(&self, engines: &Engines) -> Vec<(Puffs, f64, DVec3, DVec3)> {
        let [density, speed] = self.stream();
        let jets = self.fire.jets.iter().map(|&(engine, jet)| {
            let opacity = jet.puffs.opacity(engines.level(engine), density);
            let [place, direction] = engines.now(engine, jet.place, jet.direction);
            (jet.puffs, opacity, place, direction)
        });
        let plasma = Plasma::trail(self.hull.size);
        let hot = Plasma::default().strength(density, speed) > 0.0;
        let hot = f64::from(u8::from(hot));
        let glow = hot * plasma.by_air.of(friction(density, speed));
        jets.chain([(plasma, glow, DVec3::ZERO, DVec3::ZERO)])
            .collect()
    }
}

/// The engines, and the time.
#[derive(SystemParam)]
pub(crate) struct Engines<'w, 's> {
    clock: Res<'w, Clock>,
    throttles: Query<'w, 's, &'static Throttle>,
    ramjets: Query<'w, 's, &'static Breathing>,
    swivels: Query<'w, 's, &'static Swivel>,
}

impl Engines<'_, '_> {
    /// How much an engine does, from 0 to 1.
    pub(crate) fn level(&self, engine: Entity) -> f64 {
        // What a ramjet does depends on the air, and not only on its lever.
        if let Ok(breathing) = self.ramjets.get(engine) {
            return breathing.glow();
        }
        let throttle = self.throttles.get(engine).copied().unwrap_or_default();
        // Before the first step no engine has run yet.
        if self.clock.now() == 0.0 {
            throttle.lever
        } else {
            throttle.level
        }
    }

    /// The place and the direction of something behind an engine that may have turned.
    fn now(&self, engine: Entity, place: DVec3, direction: DVec3) -> [DVec3; 2] {
        let swivel = self.swivels.get(engine);
        swivel.map_or([place, direction], |swivel| swivel.carry(place, direction))
    }
}
// ANCHOR_END: jets

// ANCHOR: blow
/// Lets every jet blow out the puffs that were due since the last picture.
fn blow(
    engines: Engines,
    ships: Query<Burning>,
    planets: Query<(&State, &Rotation), With<Celestial>>,
    sunlight: Sunlight,
    daylights: Daylights,
    mut smoke: ResMut<Smoke>,
) {
    let clock = &engines.clock;
    let now = clock.now();
    let Smoke { puffs, due, dice } = &mut *smoke;
    // The clock can be set back.
    puffs.retain(|puff| (0.0..puff.kind.life).contains(&(now - puff.born)));
    due.retain(|_, next| (now - 1.0..now + 1.0).contains(next));

    for ship in &ships {
        let Ok((planet, rotation)) = planets.get(ship.orbits.0) else {
            continue;
        };
        let to_ground = rotation.0.attitude_at(clock.date()).inverse();
        let place = to_ground * (ship.state.position - planet.position);
        let velocity = to_ground * (ship.state.velocity - planet.velocity)
            - rotation.0.velocity_of_ground(place);
        let to_ground = to_ground * ship.attitude.0.attitude;
        let height = ship
            .nearby
            .0
            .as_ref()
            .map_or(f64::MAX, |near| near.height());
        let up = place.normalize_or(DVec3::Y);
        let light = || {
            let to_sun = sunlight.direction(ship.state.position)?;
            Some(daylights.at(ship.state.position, to_sun))
        };
        let mut known = None;

        for (number, (kind, opacity, from, direction)) in (0..).zip(ship.jets(&engines))
        {
            if opacity < 0.01 {
                due.remove(&(ship.entity, number));
                continue;
            }
            let Some(light) = known.or_else(light) else {
                continue;
            };
            known = Some(light);
            let trail = Trail::new(&kind, velocity.length());
            // What burns when a scenario begins has been burning before.
            let start = if now == 0.0 { -kind.life } else { now };
            let next = due.entry((ship.entity, number)).or_insert(start);
            *next = next.max(now - kind.life);
            let from = to_ground * from;
            // ANCHOR: births
            while *next <= now {
                let mixed = direction + kind.spread * dice.vector();
                puffs.push(Puff {
                    kind,
                    trail,
                    opacity,
                    planet: ship.orbits.0,
                    born: *next,
                    place: place + from - velocity * (now - *next),
                    velocity: velocity + kind.speed * (to_ground * mixed),
                    room: height + from.dot(up),
                    aside: up.cross(dice.vector()).normalize_or_zero(),
                    light,
                    looks: dice.roll(),
                });
                *next += 1.0 / trail.rate;
            }
            // ANCHOR_END: births
        }
    }
}
// ANCHOR_END: blow

// ANCHOR: smoke
/// The puffs on the graphics card.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SmokeMaterial {
    /// The direction to the Sun, and its light in lux.
    #[uniform(0)]
    sun: Vec4,
    #[texture(1)]
    #[sampler(2)]
    grain: Handle<Image>,
    #[storage(100, read_only)]
    airs: Handle<ShaderBuffer>,
    #[texture(101, dimension = "2d_array")]
    rays: Handle<Image>,
    #[texture(102, dimension = "2d_array")]
    #[sampler(103)]
    glows: Handle<Image>,
}

/// What the vertex shader wants to know about a corner of a puff, besides the center: which
/// corner it is, and four numbers and two lights as `Corner` in `smoke.wesl` has them.
const CORNER: MeshVertexAttribute =
    MeshVertexAttribute::new("Corner", 0x6f72_6269_0001, VertexFormat::Float32x2);
const LOOKS: MeshVertexAttribute =
    MeshVertexAttribute::new("Looks", 0x6f72_6269_0002, VertexFormat::Float32x4);
const RAY: MeshVertexAttribute =
    MeshVertexAttribute::new("Ray", 0x6f72_6269_0003, VertexFormat::Float32x3);
const SKY: MeshVertexAttribute =
    MeshVertexAttribute::new("Sky", 0x6f72_6269_0004, VertexFormat::Float32x3);
const GROUND: MeshVertexAttribute =
    MeshVertexAttribute::new("Ground", 0x6f72_6269_0007, VertexFormat::Float32x4);

impl Material for SmokeMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://orbiter_view/smoke.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://orbiter_view/smoke.wesl".into()
    }

    /// The color is multiplied with the opacity already. So a puff can also give light
    /// without taking any away.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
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
        layout: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let layout = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            CORNER.at_shader_location(1),
            LOOKS.at_shader_location(2),
            RAY.at_shader_location(3),
            SKY.at_shader_location(4),
            GROUND.at_shader_location(5),
        ])?;
        descriptor.vertex.buffers = vec![layout];
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// A puff as the camera sees it: `Corner` in `smoke.wesl`.
#[derive(Clone, Copy, Debug)]
struct Seen {
    center: Vec3,
    looks: Vec4,
    ray: Vec3,
    sky: Vec3,
    ground: Vec4,
}

/// Four corners for every puff, and two triangles between them.
fn squares(puffs: &[Seen]) -> Mesh {
    const CORNERS: [Vec2; 4] = [
        Vec2::new(-1.0, -1.0),
        Vec2::new(1.0, -1.0),
        Vec2::new(1.0, 1.0),
        Vec2::new(-1.0, 1.0),
    ];
    fn four<T: Copy>(puffs: &[Seen], of: fn(&Seen) -> T) -> Vec<T> {
        puffs.iter().flat_map(|puff| [of(puff); 4]).collect()
    }
    let firsts = (0..puffs.len() as u32).map(|puff| 4 * puff);
    let triangles =
        firsts.flat_map(|first| [0, 1, 2, 0, 2, 3].map(|next| first + next));
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, four(puffs, |puff| puff.center))
    .with_inserted_attribute(CORNER, CORNERS.repeat(puffs.len()))
    .with_inserted_attribute(LOOKS, four(puffs, |puff| puff.looks))
    .with_inserted_attribute(RAY, four(puffs, |puff| puff.ray))
    .with_inserted_attribute(SKY, four(puffs, |puff| puff.sky))
    .with_inserted_attribute(GROUND, four(puffs, |puff| puff.ground))
    .with_inserted_indices(Indices::U32(triangles.collect()))
}

/// Shows the puffs, the farthest one first.
fn show_smoke(
    (clock, eye, smoke): (Res<Clock>, Res<Eye>, Res<Smoke>),
    planets: Query<(&State, &Rotation), With<Celestial>>,
    sunlight: Sunlight,
    cloud: Single<
        (&Mesh3d, &MeshMaterial3d<SmokeMaterial>, &mut Visibility),
        Without<Celestial>,
    >,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SmokeMaterial>>,
) {
    let (mesh, material, mut visibility) = cloud.into_inner();
    let seen = smoke.puffs.iter().filter_map(|puff| {
        let (planet, rotation) = planets.get(puff.planet).ok()?;
        let turn = rotation.0.attitude_at(clock.date());
        let age = clock.now() - puff.born;
        let (place, height) = puff.place(age);
        let looks = [
            puff.kind.diameter(age) / 2.0,
            puff.opacity(age),
            f64::from(u8::from(puff.kind.glows)),
            puff.looks,
        ];
        Some(Seen {
            center: frame::relative(planet.position + turn * place, eye.0),
            looks: Vec4::from_array(looks.map(|x| x as f32)),
            ray: puff.light.ray.as_vec3(),
            sky: puff.light.sky.as_vec3(),
            ground: frame::direction(turn * puff.up()).extend(height as f32),
        })
    });
    let mut seen: Vec<_> = seen.collect();
    let distance = |puff: &Seen| puff.center.length();
    seen.sort_by(|a, b| distance(b).total_cmp(&distance(a)));
    visibility.set_if_neq(if seen.is_empty() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
    if seen.is_empty() {
        return;
    }
    if let Err(error) = meshes.insert(&mesh.0, squares(&seen)) {
        error!("{error}");
    }
    if let (Some(to_sun), Some(strength), Some(mut material)) = (
        sunlight.direction(eye.0),
        sunlight.strength(eye.0),
        materials.get_mut(material),
    ) {
        material.sun = frame::direction(to_sun).extend(strength as f32);
    }
}
// ANCHOR_END: smoke

// ANCHOR: glow
/// Something that glows: a flame, the hot air in front of a ship or behind it, or a lamp.
#[derive(Clone, Copy, Debug)]
struct Glow {
    /// Where it begins, as seen from the camera.
    begin: Vec3,
    /// Where it goes, with the length 1. A lamp has its color here.
    axis: Vec3,
    length: f32,
    width: f32,
    kind: GlowKind,
    /// From 0 to 1.
    strength: f32,
    /// See [`Plume`].
    widening: f32,
    knots: f32,
}

/// The number is that of the constants in `flame.wesl`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum GlowKind {
    Flame = 0,
    Front = 1,
    Back = 2,
    Lamp = 3,
}

impl Glow {
    /// The corners of a box in which everything of it is.
    fn corners(&self) -> [Vec3; 8] {
        if self.kind == GlowKind::Lamp {
            return std::array::from_fn(|corner| {
                let end = |bit: usize| 2.0 * (corner >> bit & 1) as f32 - 1.0;
                self.begin + self.width * Vec3::new(end(0), end(1), end(2))
            });
        }
        let side = self.axis.any_orthonormal_vector();
        let other = self.axis.cross(side);
        let is_flame = self.kind == GlowKind::Flame;
        let widening = if is_flame { 1.7 * self.widening } else { 0.0 };
        let half = 1.5 * self.width + widening * self.length;
        let first = if is_flame { 0.0 } else { -self.width };
        std::array::from_fn(|corner| {
            let end = |bit: usize| if corner >> bit & 1 == 1 { 1.0 } else { -1.0 };
            let along = if corner >> 2 & 1 == 1 {
                self.length
            } else {
                first
            };
            self.begin + half * (end(0) * side + end(1) * other) + along * self.axis
        })
    }
}

/// Everything that glows on the graphics card.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct GlowMaterial {
    #[storage(100, read_only)]
    airs: Handle<ShaderBuffer>,
    #[texture(101, dimension = "2d_array")]
    rays: Handle<Image>,
    #[texture(102, dimension = "2d_array")]
    #[sampler(103)]
    glows: Handle<Image>,
}

/// The rest of `Corner` in `flame.wesl`.
const BEGIN: MeshVertexAttribute =
    MeshVertexAttribute::new("Begin", 0x6f72_6269_0005, VertexFormat::Float32x4);
const AXIS: MeshVertexAttribute =
    MeshVertexAttribute::new("Axis", 0x6f72_6269_0006, VertexFormat::Float32x4);

impl Material for GlowMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://orbiter_view/flame.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://orbiter_view/flame.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }

    /// In front of the smoke, which begins behind it.
    fn depth_bias(&self) -> f32 {
        1.0
    }

    fn enable_shadows() -> bool {
        false
    }

    fn enable_prepass() -> bool {
        false
    }

    /// Only the far sides of a box are drawn, so that there are some also from inside.
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let layout = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            BEGIN.at_shader_location(1),
            AXIS.at_shader_location(2),
            LOOKS.at_shader_location(3),
        ])?;
        descriptor.vertex.buffers = vec![layout];
        descriptor.primitive.cull_mode = Some(Face::Front);
        Ok(())
    }
}

/// Boxes for the graphics card.
fn boxes(glows: &[Glow]) -> Mesh {
    /// The sides of a box whose corners are numbered by the bits x, y and z.
    const SIDES: [[u32; 4]; 6] = [
        [0, 2, 3, 1],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ];
    let eight = |of: fn(&Glow) -> Vec4| -> Vec<Vec4> {
        glows.iter().flat_map(|glow| [of(glow); 8]).collect()
    };
    let corners: Vec<_> = glows.iter().flat_map(Glow::corners).collect();
    let firsts = (0..glows.len() as u32).map(|glow| 8 * glow);
    let triangles = firsts.flat_map(|first| {
        let sides = SIDES.iter().flat_map(|&[a, b, c, d]| [a, b, c, a, c, d]);
        sides.map(move |corner| first + corner)
    });
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
    .with_inserted_attribute(BEGIN, eight(|glow| glow.begin.extend(glow.length)))
    .with_inserted_attribute(AXIS, eight(|glow| glow.axis.extend(glow.width)))
    .with_inserted_attribute(
        LOOKS,
        eight(|glow| {
            let kind = f32::from(glow.kind as u8);
            Vec4::new(kind, glow.strength, glow.widening, glow.knots)
        }),
    )
    .with_inserted_indices(Indices::U32(triangles.collect()))
}
// ANCHOR_END: glow

// ANCHOR: show_fire
/// The flames of a ship.
fn flames(ship: &BurningItem, engines: &Engines, eye: DVec3) -> Vec<Glow> {
    let plume = Plume::at(ship.nearby.pressure());
    let attitude = ship.attitude.0.attitude;
    let burning = (0..)
        .zip(&ship.fire.flames)
        .filter_map(|(number, burning)| {
            let &(engine, flame) = burning;
            let level = engines.level(engine);
            let [place, direction] = engines.now(engine, flame.place, flame.direction);
            // Another number for every moment and every flame.
            let moment = engines.clock.now().to_bits();
            let chance = Dice(moment.wrapping_add(number)).roll();
            (level > 0.0).then(|| Glow {
                begin: frame::relative(ship.state.position + attitude * place, eye),
                axis: frame::direction(attitude * direction),
                length: (flame.length * (0.3 + 0.7 * level)) as f32,
                width: flame.width as f32,
                kind: GlowKind::Flame,
                strength: (level * (1.0 - flame.flicker * chance)) as f32,
                widening: plume.widening as f32,
                knots: plume.knots as f32,
            })
        });
    burning.collect()
}

/// The hot air around a ship: a half in front of it and one behind it, as seen from the
/// camera.
fn plasma(ship: &BurningItem, eye: DVec3) -> Vec<Glow> {
    let plasma = Plasma::default();
    let [density, speed] = ship.stream();
    let strength = plasma.strength(density, speed);
    let Some(around) = ship.nearby.0.as_ref().filter(|_| strength > 0.0) else {
        return Vec::new();
    };
    let wind = -around.stream.velocity.normalize_or(DVec3::Z);
    let half = |kind| Glow {
        begin: frame::relative(ship.state.position, eye),
        axis: frame::direction(ship.attitude.0.attitude * wind),
        length: (plasma.length * ship.hull.size) as f32,
        width: (plasma.width * ship.hull.size) as f32,
        kind,
        strength: strength as f32,
        widening: 0.0,
        knots: 0.0,
    };
    [GlowKind::Front, GlowKind::Back].map(half).into()
}

/// The lamps of a ship that others shall see and that shine at this moment.
fn beacons(ship: &BurningItem, now: f64, eye: DVec3) -> Vec<Glow> {
    let shining = ship.lamps.shining(now).map(|lamp: &lamps::Beacon| {
        let place = ship.state.position + ship.attitude.0.attitude * lamp.place;
        Glow {
            begin: frame::relative(place, eye),
            axis: DVec3::from(lamp.color).as_vec3(),
            length: 0.0,
            width: lamp.seen_from(place.distance(eye)) as f32,
            kind: GlowKind::Lamp,
            strength: 1.0,
            widening: 0.0,
            knots: 0.0,
        }
    });
    shining.collect()
}

/// Shows everything that glows.
fn show_glows(
    engines: Engines,
    eye: Res<Eye>,
    ships: Query<Burning>,
    fire: Single<(&Mesh3d, &mut Visibility), With<MeshMaterial3d<GlowMaterial>>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (mesh, mut visibility) = fire.into_inner();
    let glows = ships.iter().flat_map(|ship| {
        let mut glows = flames(&ship, &engines, eye.0);
        glows.extend(plasma(&ship, eye.0));
        glows.extend(beacons(&ship, engines.clock.now(), eye.0));
        glows
    });
    let glows: Vec<_> = glows.collect();
    visibility.set_if_neq(if glows.is_empty() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
    if !glows.is_empty()
        && let Err(error) = meshes.insert(&mesh.0, boxes(&glows))
    {
        error!("{error}");
    }
}
// ANCHOR_END: show_fire

fn light_up(
    mut commands: Commands,
    airs: Res<Airs>,
    shared: Res<Shared>,
    meshes: Res<Assets<Mesh>>,
    mut smokes: ResMut<Assets<SmokeMaterial>>,
    mut glowing: ResMut<Assets<GlowMaterial>>,
) {
    let grain = shared.grain.clone();
    let Airs {
        airs, rays, glows, ..
    } = airs.clone();
    commands.spawn((
        Name::new("Smoke"),
        Mesh3d(meshes.reserve_handle()),
        MeshMaterial3d(smokes.add(SmokeMaterial {
            sun: Vec4::Y,
            grain,
            airs: airs.clone(),
            rays: rays.clone(),
            glows: glows.clone(),
        })),
        Visibility::Hidden,
        NoFrustumCulling,
        OfFlight,
    ));
    commands.spawn((
        Name::new("Fire"),
        Mesh3d(meshes.reserve_handle()),
        MeshMaterial3d(glowing.add(GlowMaterial { airs, rays, glows })),
        Visibility::Hidden,
        NoFrustumCulling,
        OfFlight,
    ));
}

pub(crate) fn plugin(app: &mut App) {
    embedded_asset!(app, "smoke.wesl");
    embedded_asset!(app, "flame.wesl");
    app.init_flight_resource::<Smoke>()
        .add_plugins((
            MaterialPlugin::<SmokeMaterial>::default(),
            MaterialPlugin::<GlowMaterial>::default(),
        ))
        .add_systems(BeginFlight, light_up)
        .add_systems(
            PostUpdate,
            ((blow, show_smoke).chain(), show_glows).in_set(crate::Place),
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glow(kind: GlowKind) -> Glow {
        Glow {
            begin: Vec3::new(3.0, -2.0, -20.0),
            axis: Vec3::new(1.0, 2.0, -2.0) / 3.0,
            length: 12.0,
            width: 1.0,
            kind,
            strength: 1.0,
            widening: 0.4,
            knots: 0.0,
        }
    }

    /// Bevy sees a triangle from the side to which this vector points.
    #[test]
    fn the_sides_of_a_box_face_outward() {
        for kind in [GlowKind::Flame, GlowKind::Front, GlowKind::Lamp] {
            let glow = glow(kind);
            let corners = glow.corners();
            let center = corners.iter().sum::<Vec3>() / 8.0;
            let mesh = boxes(&[glow]);
            let order: Vec<_> = mesh.indices().expect("triangles").iter().collect();
            assert_eq!(order.len(), 36);
            for triangle in order.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|i| corners[triangle[i]]);
                let front = (b - a).cross(c - a);
                assert!(front.dot(a - center) > 0.0, "{triangle:?}");
            }
        }
    }

    #[test]
    fn a_puff_stays_above_the_ground() {
        let air = Daylight {
            ray: DVec3::ONE,
            sky: DVec3::ZERO,
            up: DVec3::Y,
            depth: 1.0,
        };
        let kind = Plasma::trail(1.0);
        let puff = Puff {
            kind,
            trail: Trail::new(&kind, 0.0),
            opacity: 1.0,
            planet: Entity::PLACEHOLDER,
            born: 0.0,
            place: DVec3::Y * 6.4e6,
            velocity: DVec3::NEG_Y * 200.0,
            room: 5.0,
            aside: DVec3::X,
            light: air,
            looks: 0.0,
        };
        let (place, height) = puff.place(0.4);
        assert!((0.0..1.0).contains(&height), "{height}");
        // What it cannot fall, it goes to the side.
        assert!(place.x > 30.0, "{place}");
    }

    #[test]
    fn dice_are_fair_and_always_the_same() {
        let mut dice = Dice::default();
        let numbers: Vec<_> = (0..10_000).map(|_| dice.roll()).collect();
        let mean = numbers.iter().sum::<f64>() / 1e4;
        assert!((mean - 0.5).abs() < 0.01, "{mean}");
        assert_eq!(Dice::default().roll(), numbers[0]);
    }
}
