//! The ground of planets and moons, tile by tile.
//!
//! New: in the original this is the work of the graphics client.
//!
//! A planet with pictures of its parts is a ball only from far away. When the camera
//! comes nearer, the ball disappears, and tiles take its place. Which ones is decided
//! anew in every frame (`orbiter_core::cover`), and those that are missing are read in
//! the background.

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::image::{ImageAddressMode, ImageSampler};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::encase::StorageBuffer;
use bevy::render::render_resource::{AsBindGroup, ShaderType, TextureFormat};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use orbiter_core::archive::TileSource;
use orbiter_core::config::Config;
use orbiter_core::cover::{Supply, Viewer};
use orbiter_core::elevation::Relief;
use orbiter_core::files::Installation;
use orbiter_core::frames::Place;
use orbiter_core::glam::DVec3;
use orbiter_core::patch::Patch;
use orbiter_core::pictures::Picture;
use orbiter_core::tiles::{Layer, Tile};
use orbiter_sim::celestials::{Celestial, Radius, Rotation};
use orbiter_sim::session::OfFlight;
use orbiter_sim::{Clock, State};

use crate::air::Airs;
use crate::clouds::{Ceiling, Gathering, Overcast};
use crate::globes::{Light, Pictures, Sunlight, image};
use crate::{Eye, frame};

// ANCHOR: material
/// The ground of a tile.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct GroundMaterial {
    /// What all tiles of a planet have in common. It changes with every frame.
    #[storage(0, read_only)]
    country: Handle<ShaderBuffer>,
    /// The colors, with an opacity where water is.
    #[texture(1)]
    #[sampler(2)]
    picture: Handle<Image>,
    /// The lights at night.
    #[texture(3)]
    #[sampler(4)]
    cities: Handle<Image>,
    /// A pattern for the ground close by, and how often it is repeated on the picture.
    #[texture(5)]
    #[sampler(6)]
    grain: Handle<Image>,
    #[uniform(7)]
    repeats: f32,
    /// The clouds above, for their shadows.
    #[texture(8)]
    #[sampler(9)]
    clouds: Handle<Image>,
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

/// The light on a planet, and where the planet is.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct Country {
    light: Light,
    ceiling: Ceiling,
    /// The center as seen from the camera, in meters.
    center: Vec3,
    radius: f32,
}

impl Material for GroundMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://orbiter_view/terrain.wesl".into()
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

impl Country {
    /// The bytes for the graphics card.
    fn buffer(&self) -> ShaderBuffer {
        let mut bytes = StorageBuffer::new(Vec::<u8>::new());
        if let Err(error) = bytes.write(self) {
            error!("{error}");
        }
        ShaderBuffer::new(bytes.into_inner(), RenderAssetUsages::RENDER_WORLD)
    }
}

// ANCHOR: stock
/// All pictures and heights of a planet that are on the disk.
struct Stock {
    /// The mean radius, in meters.
    radius: f64,
    /// The highest mountain, in meters.
    highest: f64,
    pictures: TileSource,
    /// Water and lights.
    masks: TileSource,
    relief: Option<Relief>,
}

impl Stock {
    /// `None` if the planet has no pictures of its parts.
    fn open(orbiter: &Installation, planet: &str, radius: f64) -> Option<Self> {
        let pictures = TileSource::open(orbiter, planet, Layer::Surf);
        if pictures.is_empty() {
            return None;
        }
        // The ships have a relief of their own, so that nobody waits for the other.
        let relief = Relief::open(orbiter, planet, radius).unwrap_or_else(|error| {
            warn!("{error}");
            None
        });
        let file = orbiter.read(&format!("Config/{planet}.cfg")).ok();
        let config = file.as_ref().map(|file| Config::parse(&file.text));
        let highest = config.and_then(|config| config.number("MaxElevation").ok()?);
        Some(Self {
            radius,
            highest: highest.unwrap_or(0.0),
            pictures,
            masks: TileSource::open(orbiter, planet, Layer::Mask),
            relief,
        })
    }

    // ANCHOR: worth
    /// Whether it makes sense to draw this tile and not a quarter of its parent.
    fn is_worth(&self, tile: Tile, viewer: &Viewer) -> bool {
        /// Below this one the cells of the net are five meters wide.
        const FINEST: u32 = 21;
        self.pictures.has(tile)
            || self.relief.as_ref().is_some_and(|relief| {
                let width = Tile::size(tile.level).to_radians() * self.radius;
                let is_near = viewer.distance(tile) < 2.0 * width;
                relief.is_made_for(tile) || is_near && tile.level <= FINEST
            })
    }
    // ANCHOR_END: worth

    // ANCHOR: cut
    /// Reads everything about a tile.
    fn cut(&self, tile: Tile) -> Cut {
        let read =
            |source: &TileSource, tile| Some(Picture::dds(&source.read(tile)?)?.0);
        let source = tile.ancestors().find(|&tile| self.pictures.has(tile));
        let picture = read(&self.pictures, tile);
        let mask = picture.as_ref().and_then(|_| read(&self.masks, tile));
        let cities = mask.as_ref().filter(|mask| {
            let is_light = |pixel: &[u8; 4]| pixel[..3].iter().any(|part| *part > 8);
            mask.pixels.iter().any(is_light)
        });
        let cities = cities.map(|mask| of_a_tile(&mask.halved()));
        let picture = picture.map(|mut picture| {
            // Water becomes the opacity of the picture.
            let water = mask.iter().flat_map(|mask| &mask.pixels);
            let water = water.map(|pixel| 255 - pixel[3]);
            let water = water.chain(std::iter::repeat(0));
            for (pixel, water) in picture.pixels.iter_mut().zip(water) {
                pixel[3] = water;
            }
            of_a_tile(&picture)
        });
        let heights = self.relief.as_ref().and_then(|relief| relief.below(tile));
        let patch = Patch::new(tile, self.radius, heights.as_deref());
        Cut {
            mesh: mesh(&patch, tile, source.unwrap_or(tile)),
            middle: patch.middle,
            picture,
            cities,
            repeats: f64::from(1u32 << (25 - source.unwrap_or(tile).level)) as f32,
        }
    }
    // ANCHOR_END: cut
}
// ANCHOR_END: stock

/// A tile, ready for the graphics card.
struct Cut {
    mesh: Mesh,
    /// The middle of the tile, in the axes of the planet.
    middle: DVec3,
    /// Its picture, if it has one of its own.
    picture: Option<Image>,
    cities: Option<Image>,
    /// How often the grain is repeated on the picture: every ten meters.
    repeats: f32,
}

/// The picture of a tile. It ends at its edges.
fn of_a_tile(picture: &Picture) -> Image {
    let mut image = image(picture);
    if let ImageSampler::Descriptor(sampler) = &mut image.sampler {
        sampler.address_mode_u = ImageAddressMode::ClampToEdge;
    }
    image
}

// ANCHOR: mesh
/// The net of a tile with a picture that belongs to the tile itself or to one around it.
fn mesh(patch: &Patch, tile: Tile, source: Tile) -> Mesh {
    let smaller = f64::from(1u32 << (tile.level - source.level));
    let corner = [
        f64::from(tile.column) - f64::from(source.column) * smaller,
        f64::from(tile.row) - f64::from(source.row) * smaller,
    ];
    let on_source = |place: &[f64; 2]| {
        let [u, v] = [0, 1].map(|axis| ((corner[axis] + place[axis]) / smaller) as f32);
        Vec2::new(u, v)
    };
    let directions = |vectors: &[DVec3]| -> Vec<Vec3> {
        vectors.iter().copied().map(frame::direction).collect()
    };
    let pictures: Vec<_> = patch.on_picture.iter().map(on_source).collect();
    let corners = Patch::triangles().flatten().collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, directions(&patch.points))
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, directions(&patch.normals))
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, pictures)
    .with_inserted_indices(Indices::U32(corners))
}
// ANCHOR_END: mesh

// ANCHOR: land
/// The ground of a planet as far as it has been read.
#[derive(Component)]
struct Land {
    stock: Arc<Stock>,
    pieces: BTreeMap<Tile, Piece>,
    country: Handle<ShaderBuffer>,
    /// The number of this frame.
    now: u64,
}

/// A tile that is on its way, or in the scene.
enum Piece {
    Coming(Task<Cut>),
    Ready(Ready),
}

struct Ready {
    entity: Entity,
    picture: Handle<Image>,
    cities: Handle<Image>,
    /// The number of the frame in which somebody needed it last.
    used: u64,
}

/// A tile in the scene.
#[derive(Component)]
#[relationship(relationship_target = Pieces)]
#[require(OfFlight)]
struct PieceOf {
    #[relationship]
    planet: Entity,
    /// Its place in the axes of the planet.
    middle: DVec3,
}

/// The tiles of a planet. They disappear with it.
#[derive(Component)]
#[relationship_target(relationship = PieceOf, linked_spawn)]
struct Pieces(Vec<Entity>);
// ANCHOR_END: land

/// Finding out what there is for a planet takes a moment, too.
#[derive(Component)]
struct Opening(Task<Option<Stock>>);

/// Looks for the tiles of every new body.
fn open(
    mut commands: Commands,
    bodies: Query<(Entity, &Name, &Radius), Added<Celestial>>,
    pictures: Option<Res<Pictures>>,
) {
    let Some(Pictures(orbiter)) = pictures.as_deref() else {
        return;
    };
    for (entity, name, &Radius(radius)) in &bodies {
        let (orbiter, name) = (orbiter.clone(), name.to_string());
        let opening = AsyncComputeTaskPool::get()
            .spawn(async move { Stock::open(&orbiter, &name, radius) });
        commands.entity(entity).insert(Opening(opening));
    }
}

/// Begins with the ground of a planet when it is clear whether there are clouds above it.
fn settle(
    mut commands: Commands,
    mut bodies: Query<(Entity, &mut Opening), Without<Gathering>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    for (entity, mut opening) in &mut bodies {
        let Some(stock) = block_on(poll_once(&mut opening.0)) else {
            continue;
        };
        commands.entity(entity).remove::<Opening>();
        if let Some(stock) = stock {
            commands.entity(entity).insert(Land {
                stock: Arc::new(stock),
                pieces: BTreeMap::new(),
                country: buffers.add(Country::default().buffer()),
                now: 0,
            });
        }
    }
}

/// What the tiles of all planets share.
#[derive(Resource)]
pub(crate) struct Shared {
    darkness: Handle<Image>,
    pub(crate) grain: Handle<Image>,
}

impl FromWorld for Shared {
    fn from_world(world: &mut World) -> Self {
        let black = Picture {
            width: 1,
            height: 1,
            pixels: vec![[0, 0, 0, 255]],
        };
        let mut grain = image(&grain());
        // These are not colors but numbers, and they go on in both directions.
        grain.texture_descriptor.format = TextureFormat::Rgba8Unorm;
        if let ImageSampler::Descriptor(sampler) = &mut grain.sampler {
            sampler.address_mode_v = ImageAddressMode::Repeat;
        }
        let mut images = world.resource_mut::<Assets<Image>>();
        Self {
            darkness: images.add(image(&black)),
            grain: images.add(grain),
        }
    }
}

// ANCHOR: grain
/// A pattern of spots of several sizes, in shades of gray. Its right edge fits to the
/// left one, and the lower edge to the upper one.
fn grain() -> Picture {
    const SIZE: usize = 256;
    // Numbers that look like chance and are always the same (SplitMix64).
    let chance = |x: usize, y: usize, octave: usize| {
        let seed = (octave * SIZE + y) * SIZE + x;
        let mixed = (seed as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) >> 48) as f64 / 65_535.0
    };
    let gray = |x: usize, y: usize| {
        let octaves = (4..=7).map(|octave| {
            let spots = 1 << octave;
            let size = SIZE / spots;
            let [column, row] = [x / size, y / size];
            let [s, t] = [x, y].map(|at| {
                let part = (at % size) as f64 / size as f64;
                part * part * (3.0 - 2.0 * part)
            });
            let at = |dx, dy| chance((column + dx) % spots, (row + dy) % spots, octave);
            let above = at(0, 0) * (1.0 - s) + at(1, 0) * s;
            let below = at(0, 1) * (1.0 - s) + at(1, 1) * s;
            above * (1.0 - t) + below * t
        });
        // The mean of several numbers is seldom far from the middle, so it is stretched.
        (octaves.sum::<f64>() / 4.0 - 0.5) * 2.0 + 0.5
    };
    let pixels = (0..SIZE).flat_map(|y| (0..SIZE).map(move |x| (x, y)));
    let pixels = pixels.map(|(x, y)| {
        let [part, whole] = [(gray(x, y).clamp(0.0, 1.0) * 255.0) as u8, 255];
        [part, part, part, whole]
    });
    Picture {
        width: SIZE,
        height: SIZE,
        pixels: pixels.collect(),
    }
}
// ANCHOR_END: grain

/// So many tiles are read at the same time.
const HANDS: usize = 12;
/// So many tiles are kept, even if some of them are not needed now.
const KEPT: usize = 700;

// ANCHOR: survey
/// Chooses the tiles that this frame needs, and sends for those that are missing.
fn survey(
    clock: Res<Clock>,
    eye: Res<Eye>,
    lens: Single<&Projection, With<Camera3d>>,
    mut planets: Query<
        (&State, &Rotation, &mut Land, &mut Visibility),
        Without<PieceOf>,
    >,
    mut tiles: Query<&mut Visibility, With<PieceOf>>,
) {
    let Projection::Perspective(lens) = *lens else {
        return;
    };
    // One point of a picture for each pixel, if the window has 1080 rows.
    let coarseness = 512.0 * 2.0 * (f64::from(lens.fov) / 2.0).tan() / 1080.0;
    for (state, Rotation(spin), mut land, mut ball) in &mut planets {
        let to_planet = spin.attitude_at(clock.date()).inverse();
        let place = to_planet * (eye.0 - state.position);
        land.now += 1;
        let chosen = land.choose(place, coarseness);
        // The ball stays until there is something better.
        ball.set_if_neq(if chosen.is_empty() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        for piece in land.ready() {
            let is_shown = chosen.contains(&piece.entity);
            if let Ok(mut visibility) = tiles.get_mut(piece.entity) {
                visibility.set_if_neq(if is_shown {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
    }
}

impl Land {
    fn ready(&self) -> impl Iterator<Item = &Ready> {
        self.pieces.values().filter_map(|piece| match piece {
            Piece::Ready(ready) => Some(ready),
            Piece::Coming(_) => None,
        })
    }

    /// The tiles for an eye at a place in the axes of the planet. There are none if the
    /// planet is so far away that a ball is good enough.
    fn choose(&mut self, eye: DVec3, coarseness: f64) -> Vec<Entity> {
        const FAR: f64 = 60.0;
        let stock = Arc::clone(&self.stock);
        let Stock { radius, .. } = *stock;
        if eye.length() * coarseness > FAR * radius * 0.4 {
            return Vec::new();
        }
        let place = Place::from(eye);
        let relief = stock.relief.as_ref();
        let ground = relief.map(|relief| relief.ground(place, place.radius - radius));
        let elevation = ground.unwrap_or_default().elevation;
        let viewer = Viewer {
            eye,
            ground: radius + elevation,
            highest: stock.highest - elevation,
            coarseness,
        };

        let mut wishes = Vec::new();
        let is_worth = |tile: Tile| stock.is_worth(tile, &viewer);
        let now = self.now;
        let mut ask = |tile: Tile| match self.pieces.get_mut(&tile) {
            Some(Piece::Ready(ready)) => {
                // Also a tile that waits for its neighbors is needed.
                ready.used = now;
                Supply::Ready
            }
            Some(Piece::Coming(_)) => Supply::Coming,
            // All four are needed if one of them is worth it.
            None if tile
                .parent()
                .is_none_or(|parent| parent.children().into_iter().any(is_worth)) =>
            {
                wishes.push(tile);
                Supply::Coming
            }
            None => Supply::Missing,
        };
        // Without its two halves, a planet has no ground.
        let has_halves = Tile::ROOTS.map(&mut ask) == [Supply::Ready; 2];
        let tiles = if has_halves {
            viewer.cover(ask)
        } else {
            Vec::new()
        };
        self.send_for(wishes, &viewer);
        let entities = tiles
            .iter()
            .filter_map(|tile| match self.pieces.get(tile)? {
                Piece::Ready(ready) => Some(ready.entity),
                Piece::Coming(_) => None,
            });
        entities.collect()
    }

    /// Starts to read tiles, the largest and nearest ones first.
    fn send_for(&mut self, mut wishes: Vec<Tile>, viewer: &Viewer) {
        let coming = self.pieces.len() - self.ready().count();
        wishes.sort_by(|a, b| {
            let distances = [a, b].map(|tile| viewer.distance(*tile));
            let nearer = distances[0].total_cmp(&distances[1]);
            a.level.cmp(&b.level).then(nearer)
        });
        for tile in wishes.into_iter().take(HANDS.saturating_sub(coming)) {
            let stock = Arc::clone(&self.stock);
            let task =
                AsyncComputeTaskPool::get().spawn(async move { stock.cut(tile) });
            self.pieces.insert(tile, Piece::Coming(task));
        }
    }
}
// ANCHOR_END: survey

// ANCHOR: arrive
/// Puts the tiles that have been read into the scene, and forgets those that nobody has
/// needed for the longest time.
fn arrive(
    mut commands: Commands,
    mut planets: Query<(Entity, &mut Land, Option<&Overcast>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<GroundMaterial>>,
    shared: Res<Shared>,
    airs: Res<Airs>,
) {
    for (planet, mut land, overcast) in &mut planets {
        let land = &mut *land;
        let clouds = overcast.map_or(&shared.darkness, |overcast| &overcast.picture);
        let mut cuts = Vec::new();
        for (tile, piece) in &mut land.pieces {
            if let Piece::Coming(task) = piece
                && let Some(cut) = block_on(poll_once(task))
            {
                cuts.push((*tile, cut));
            }
        }
        for (tile, cut) in cuts {
            let parent = tile.parent().and_then(|tile| land.pieces.get(&tile));
            let borrowed = match parent {
                Some(Piece::Ready(Ready {
                    picture, cities, ..
                })) => Some([picture, cities].map(Handle::clone)),
                _ => None,
            };
            let own = cut.picture.map(|picture| {
                let cities = cut.cities.map(|cities| images.add(cities));
                [
                    images.add(picture),
                    cities.unwrap_or_else(|| shared.darkness.clone()),
                ]
            });
            let Some([picture, cities]) = own.or(borrowed) else {
                // Its parent has been forgotten in the meantime.
                land.pieces.remove(&tile);
                continue;
            };
            let entity = commands.spawn((
                PieceOf {
                    planet,
                    middle: cut.middle,
                },
                Mesh3d(meshes.add(cut.mesh)),
                MeshMaterial3d(materials.add(GroundMaterial {
                    country: land.country.clone(),
                    picture: picture.clone(),
                    cities: cities.clone(),
                    grain: shared.grain.clone(),
                    repeats: cut.repeats,
                    clouds: clouds.clone(),
                    airs: airs.airs.clone(),
                    rays: airs.rays.clone(),
                    glows: airs.glows.clone(),
                    beams: airs.beams.clone(),
                })),
                Visibility::Hidden,
            ));
            let ready = Ready {
                entity: entity.id(),
                picture,
                cities,
                used: land.now,
            };
            land.pieces.insert(tile, Piece::Ready(ready));
        }

        let too_many = land.pieces.len().saturating_sub(KEPT);
        let mut idle: Vec<_> = land
            .pieces
            .iter()
            .filter_map(|(tile, piece)| match piece {
                Piece::Ready(ready) if ready.used < land.now => {
                    Some((ready.used, *tile, ready.entity))
                }
                _ => None,
            })
            .collect();
        idle.sort_unstable();
        for (_, tile, entity) in idle.into_iter().take(too_many) {
            land.pieces.remove(&tile);
            commands.entity(entity).despawn();
        }
    }
}
// ANCHOR_END: arrive

// ANCHOR: place
/// Places the tiles around the camera, and tells them where the Sun is.
fn place(
    clock: Res<Clock>,
    eye: Res<Eye>,
    sunlight: Sunlight,
    planets: Query<(Entity, &State, &Rotation, &Land, Option<&Overcast>)>,
    mut tiles: Query<(&PieceOf, &mut Transform)>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    for (entity, state, rotation, land, overcast) in &planets {
        let surface = Light::default();
        let ceiling = |overcast| Ceiling::new(overcast, rotation, clock.date());
        let country = Country {
            light: sunlight.on(entity, false, surface).unwrap_or(surface),
            ceiling: overcast.map_or(Ceiling::CLEAR, ceiling),
            center: frame::relative(state.position, eye.0),
            radius: land.stock.radius as f32,
        };
        if let Some(mut buffer) = buffers.get_mut(&land.country) {
            *buffer = country.buffer();
        }
        let attitude = rotation.0.attitude_at(clock.date());
        let rotation = frame::rotation(attitude);
        for piece in land.ready() {
            if let Ok((piece, mut transform)) = tiles.get_mut(piece.entity) {
                let middle = state.position + attitude * piece.middle;
                transform.translation = frame::relative(middle, eye.0);
                transform.rotation = rotation;
            }
        }
    }
}
// ANCHOR_END: place

pub(crate) fn plugin(app: &mut App) {
    embedded_asset!(app, "terrain.wesl");
    app.add_plugins(MaterialPlugin::<GroundMaterial>::default())
        .init_resource::<Shared>()
        .add_systems(
            PostUpdate,
            (open, settle, arrive, survey, place)
                .chain()
                .in_set(crate::Place),
        );
}
