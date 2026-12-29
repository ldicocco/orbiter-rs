//! Surface bases in the scene: their buildings, their trains, and their lamps at night.
//!
//! New: in the original this is the work of the graphics client.
//!
//! A base is built in the background when the camera comes near, and disappears when it
//! is far away again.

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use orbiter_core::base::lights::{Lamp, Viewer};
use orbiter_core::base::shapes::{Land, Part, gather};
use orbiter_core::base::trains::{Track, Train};
use orbiter_core::base::{Base, Object};
use orbiter_core::elevation::Relief;
use orbiter_core::files::Installation;
use orbiter_core::frames::{Frame, Place};
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::mesh::{MeshGroup, Paint};
use orbiter_core::pictures::Picture;
use orbiter_sim::air::Terrain;
use orbiter_sim::bases::SurfaceBase;
use orbiter_sim::celestials::{Celestial, Orbits, Radius, Rotation};
use orbiter_sim::{Clock, State};

use crate::air::Coat;
use crate::globes::Pictures;
use crate::models::{Supplies, Texture, material, mesh};
use crate::{Eye, frame};

// ANCHOR: plan
/// Everything that is drawn of a base, in its own axes.
struct Plan {
    /// These axes, in the frame of the body.
    frame: Frame,
    strokes: Vec<Stroke>,
    /// The cabins of every train, and its track.
    trains: Vec<(Train, Track)>,
    /// The pictures by their names, for the day and for the night.
    pictures: BTreeMap<String, [Option<Picture>; 2]>,
}

/// Triangles that are drawn at once.
struct Stroke {
    group: MeshGroup,
    paint: Option<Paint>,
    picture: Option<String>,
    lies_flat: bool,
}

impl From<Part> for Stroke {
    fn from(part: Part) -> Self {
        Self {
            paint: None,
            picture: part.picture.as_ref().map(|name| format!("{name}.dds")),
            lies_flat: part.lies_flat,
            group: part.into(),
        }
    }
}

/// The ground below a base.
#[derive(Clone)]
struct Soil {
    radius: f64,
    relief: Option<Arc<Relief>>,
}

impl Soil {
    fn height(&self, place: Place) -> f64 {
        self.relief
            .as_ref()
            .map_or(0.0, |relief| relief.height(place))
    }
}

impl Plan {
    /// Builds a base. What cannot be read is left out.
    fn draw(orbiter: &Installation, base: &Base, soil: &Soil) -> Self {
        let height = |place| soil.height(place);
        let land = Land::new(base, soil.radius, &height);
        let mut parts = Vec::new();
        let mut strokes = Vec::new();
        let mut trains = Vec::new();
        for object in &base.objects {
            parts.extend(object.parts(&land));
            match object {
                Object::Scenery(scenery) => match scenery.model(orbiter, &land) {
                    Ok(model) => {
                        let name = |index: usize| model.textures.get(index)?.clone();
                        for group in model.groups {
                            let (material, picture) = (group.material, group.texture);
                            if scenery.is_painted {
                                strokes.push(Stroke {
                                    paint: material
                                        .and_then(|index| model.materials.get(index))
                                        .cloned(),
                                    picture: picture.and_then(name),
                                    lies_flat: scenery.lies_flat,
                                    group,
                                });
                            } else {
                                parts.push(Part {
                                    picture: scenery.picture.clone(),
                                    lies_flat: scenery.lies_flat,
                                    corners: group.corners,
                                    triangles: group.triangles,
                                });
                            }
                        }
                    }
                    Err(error) => warn!("{error}"),
                },
                Object::Train(train) => {
                    trains.push((train.clone(), train.track(&land)))
                }
                _ => {}
            }
        }
        strokes.extend(gather(parts).into_iter().map(Stroke::from));
        let cabins = trains.iter().map(|(train, _)| Stroke::from(train.cabin()));
        let names = strokes.iter().map(|stroke| stroke.picture.clone());
        let names = names.chain(cabins.map(|cabin| cabin.picture)).flatten();
        Self {
            frame: land.frame(),
            pictures: names.map(|name| pictures(orbiter, name)).collect(),
            strokes,
            trains,
        }
    }
}

/// A picture, and the one for the night with `_n` in its name.
fn pictures(orbiter: &Installation, name: String) -> (String, [Option<Picture>; 2]) {
    let day = orbiter.texture(&name).unwrap_or_else(|error| {
        warn!("{error}");
        None
    });
    let (stem, ending) = name.rsplit_once('.').unwrap_or((&name, "dds"));
    // Most buildings are dark at night.
    let night = orbiter.texture(&format!("{stem}_n.{ending}")).ok();
    (name, [day, night.flatten()])
}
// ANCHOR_END: plan

/// A base that is being built.
#[derive(Component)]
struct Coming(Task<Plan>);

// ANCHOR: built
/// A base in the scene.
#[derive(Component)]
struct Built {
    frame: Frame,
    soil: Soil,
    /// The materials with windows that shine at night.
    windows: Vec<Handle<Coat>>,
    /// How bright they are now.
    glow: f32,
    lamps: Option<Handle<Mesh>>,
}

/// A cabin of a train: its number, the train, and the track.
#[derive(Component)]
struct Cabin(usize, Train, Track);

/// The picture of a lamp.
#[derive(Resource)]
struct Bulb(Handle<StandardMaterial>);
// ANCHOR_END: built

// ANCHOR: approach
/// Sends for the bases near the camera, and takes those that are far away out of the
/// scene.
fn approach(
    eye: Res<Eye>,
    clock: Res<Clock>,
    pictures: Option<Res<Pictures>>,
    bodies: Query<(&State, &Radius, &Rotation, Option<&Terrain>)>,
    bases: Query<(Entity, &SurfaceBase, Has<Built>, Has<Coming>)>,
    mut commands: Commands,
) {
    /// From here, a building of a hundred meters is a point. In meters.
    const FAR: f64 = 100e3;
    let Some(Pictures(orbiter)) = pictures.as_deref() else {
        return;
    };
    for (entity, SurfaceBase { base, body }, is_built, is_coming) in &bases {
        let Ok((state, &Radius(radius), Rotation(spin), terrain)) = bodies.get(*body)
        else {
            commands.entity(entity).despawn();
            continue;
        };
        let [longitude, latitude] = base.location.map(f64::to_radians);
        let center = Place {
            longitude,
            latitude,
            radius,
        };
        let center = spin.attitude_at(clock.date()) * DVec3::from(center);
        let distance = eye.0.distance(state.position + center);
        if is_built && distance > 1.5 * FAR {
            commands
                .entity(entity)
                .remove::<Built>()
                .despawn_related::<Children>();
        } else if !is_built && !is_coming && distance < FAR {
            let (orbiter, base) = (orbiter.clone(), Arc::clone(base));
            let soil = Soil {
                radius,
                relief: terrain.map(|terrain| Arc::clone(&terrain.0)),
            };
            let draw = async move { Plan::draw(&orbiter, &base, &soil) };
            let task = AsyncComputeTaskPool::get().spawn(draw);
            commands.entity(entity).insert(Coming(task));
        }
    }
}
// ANCHOR_END: approach

// ANCHOR: build
/// Puts the bases that are ready into the scene.
fn build(
    mut bases: Query<(Entity, &SurfaceBase, &mut Coming)>,
    bodies: Query<(&Radius, Option<&Terrain>)>,
    bulb: Option<Res<Bulb>>,
    supplies: Supplies,
    mut commands: Commands,
) {
    let Supplies {
        mut meshes,
        mut images,
        mut materials,
        airs,
    } = supplies;
    /// What lies on the ground is drawn as if it were a little nearer. Otherwise it
    /// would flicker, and disappear in every bump of the ground. The unit is so small
    /// that this is about half a percent of the distance.
    const NEARER: f32 = 40_000.0;
    for (entity, SurfaceBase { base, body }, mut coming) in &mut bases {
        let Some(plan) = block_on(poll_once(&mut coming.0)) else {
            continue;
        };
        commands.entity(entity).remove::<Coming>();
        let Ok((&Radius(radius), terrain)) = bodies.get(*body) else {
            continue;
        };
        let textures: BTreeMap<_, _> = plan
            .pictures
            .iter()
            .map(|(name, pictures)| {
                let send = |picture: &Option<Picture>| {
                    Some(Texture::new(picture.as_ref()?, &mut images))
                };
                (name.as_str(), pictures.each_ref().map(send))
            })
            .collect();
        let mut windows = Vec::new();
        let mut paint = |stroke: &Stroke| {
            let [day, night] = match stroke.picture.as_deref() {
                Some(name) => textures[name].each_ref().map(Option::as_ref),
                None => [None, None],
            };
            let paint = StandardMaterial {
                emissive: LinearRgba::BLACK,
                emissive_texture: night.map(|night| night.image.clone()),
                depth_bias: if stroke.lies_flat { NEARER } else { 0.0 },
                ..material(stroke.paint.as_ref(), day)
            };
            let paint = materials.add(airs.before(paint));
            if night.is_some() {
                windows.push(paint.clone());
            }
            MeshMaterial3d(paint)
        };

        let mut children = Vec::new();
        for stroke in &plan.strokes {
            let shape = Mesh3d(meshes.add(mesh(&stroke.group)));
            let mut child = commands.spawn((shape, paint(stroke)));
            if stroke.lies_flat {
                child.insert(NotShadowCaster);
            }
            children.push(child.id());
        }
        for (train, track) in &plan.trains {
            let stroke = Stroke::from(train.cabin());
            let shape = Mesh3d(meshes.add(mesh(&stroke.group)));
            let paint = paint(&stroke);
            for number in 0..train.cabins(track, 0.0).len() {
                let cabin = Cabin(number, train.clone(), *track);
                children
                    .push(commands.spawn((cabin, shape.clone(), paint.clone())).id());
            }
        }
        let has_lamps = base.objects.iter().any(|object| {
            matches!(object, Object::RunwayLights(_) | Object::BeaconRow(_))
        });
        let lamps = bulb.as_ref().filter(|_| has_lamps).map(|bulb| {
            let lamps = meshes.add(billboards(&[], DVec3::ZERO, 1.0));
            let paint = MeshMaterial3d(bulb.0.clone());
            // They are in another place in every frame, and never hidden by themselves.
            let lamps_entity = (
                Mesh3d(lamps.clone()),
                paint,
                NoFrustumCulling,
                NotShadowCaster,
            );
            children.push(commands.spawn(lamps_entity).id());
            lamps
        });
        commands
            .entity(entity)
            .insert((
                Transform::default(),
                Visibility::default(),
                Built {
                    frame: plan.frame,
                    soil: Soil {
                        radius,
                        relief: terrain.map(|terrain| Arc::clone(&terrain.0)),
                    },
                    windows,
                    glow: 0.0,
                    lamps,
                },
            ))
            .add_children(&children);
    }
}
// ANCHOR_END: build

// ANCHOR: stay
/// Turns the bases with their planets.
fn stay(
    eye: Res<Eye>,
    clock: Res<Clock>,
    bodies: Query<(&State, &Rotation), With<Celestial>>,
    mut bases: Query<(&SurfaceBase, &Built, &mut Transform)>,
) {
    for (base, built, mut transform) in &mut bases {
        let Ok((state, Rotation(spin))) = bodies.get(base.body) else {
            continue;
        };
        let attitude = spin.attitude_at(clock.date());
        let place = state.position + attitude * built.frame.origin;
        transform.translation = frame::relative(place, eye.0);
        transform.rotation = frame::rotation(attitude * built.frame.rotation);
    }
}

/// Lets the trains go to and fro.
fn ride(clock: Res<Clock>, mut cabins: Query<(&Cabin, &mut Transform)>) {
    for (Cabin(number, train, track), mut transform) in &mut cabins {
        if let Some(&place) = train.cabins(track, clock.now()).get(*number) {
            *transform = frame::transform(place);
        }
    }
}
// ANCHOR_END: stay

// ANCHOR: shine
/// Switches the lights on and off.
fn shine(
    eye: Res<Eye>,
    clock: Res<Clock>,
    camera: Single<(&GlobalTransform, &Projection), With<Camera3d>>,
    bodies: Query<(&State, &Rotation, Has<Orbits>), With<Celestial>>,
    mut bases: Query<(&SurfaceBase, &mut Built)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Coat>>,
) {
    let star = bodies.iter().find(|(.., in_orbit)| !in_orbit);
    let (camera, projection) = *camera;
    let (Some((sun, ..)), Projection::Perspective(lens)) = (star, projection) else {
        return;
    };
    for (SurfaceBase { base, body }, mut built) in &mut bases {
        let Ok((state, Rotation(spin), _)) = bodies.get(*body) else {
            continue;
        };
        let attitude = spin.attitude_at(clock.date()) * built.frame.rotation;
        let to_base = attitude.inverse();
        let up = attitude * DVec3::Y;
        let sun = (sun.position - state.position).normalize().dot(up);

        let glow = ((0.1 - sun) / 0.2).clamp(0.0, 1.0) as f32;
        if (glow - built.glow).abs() > 0.01 {
            built.glow = glow;
            for window in &built.windows {
                if let Some(mut material) = materials.get_mut(window) {
                    material.base.emissive = LinearRgba::gray(glow);
                }
            }
        }

        let Some(lamps) = &built.lamps else { continue };
        let center =
            state.position + spin.attitude_at(clock.date()) * built.frame.origin;
        // Seen in the mirror, forwards is backwards.
        let look = camera.forward().as_dvec3() * DVec3::new(1.0, 1.0, -1.0);
        let viewer = Viewer {
            eye: to_base * (eye.0 - center),
            look: to_base * look,
            sun,
            time: clock.now(),
        };
        let height = |place| built.soil.height(place);
        let land = Land::new(base, built.soil.radius, &height);
        let shining: Vec<Lamp> = base
            .objects
            .iter()
            .flat_map(|object| match object {
                Object::RunwayLights(lights) => lights.lamps(&land, &viewer),
                Object::BeaconRow(row) => row.lamps(&land).collect(),
                _ => Vec::new(),
            })
            .collect();
        let half_angle = f64::from(lens.fov) / 2.0;
        meshes
            .insert(lamps, billboards(&shining, viewer.eye, half_angle))
            .ok();
    }
}

/// A square for every lamp that looks at the eye. A lamp far away is drawn larger than it
/// is, or nobody would see it: twice as far means half as large, but only the root of it.
/// C++: `RunwayLights::VertexArray`.
fn billboards(lamps: &[Lamp], eye: DVec3, half_angle: f64) -> Mesh {
    const SQUARE: [[f64; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let mut places = Vec::new();
    let mut colors = Vec::new();
    for lamp in lamps {
        let away = lamp.place - eye;
        let size = lamp.size * 0.15 * ((away.length() + 1.0) * half_angle).sqrt();
        let facing = DQuat::from_rotation_arc(DVec3::Z, away.normalize_or(DVec3::Z));
        for [x, y] in SQUARE {
            let place = lamp.place + facing * DVec3::new(x, y, 0.0) * size;
            places.push(frame::direction(place));
            let [red, green, blue] = lamp.color.map(|part| part as f32);
            colors.push([red, green, blue, 1.0]);
        }
    }
    let count = lamps.len() as u32;
    let pictures = SQUARE.map(|corner| corner.map(|at| ((at + 1.0) / 2.0) as f32));
    let corners = (0..count).flat_map(|lamp| [0, 1, 2, 0, 2, 3].map(|c| 4 * lamp + c));
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Y; places.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, pictures.repeat(lamps.len()))
    .with_inserted_indices(Indices::U32(corners.collect()))
}
// ANCHOR_END: shine

/// Reads the picture of a lamp.
fn screw_in(
    pictures: Option<Res<Pictures>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let Some(Pictures(orbiter)) = pictures.as_deref() else {
        return;
    };
    let picture = orbiter.texture("Ball.dds").ok().flatten();
    let texture = picture.map(|picture| Texture::new(&picture, &mut images));
    commands.insert_resource(Bulb(materials.add(StandardMaterial {
        base_color_texture: texture.map(|texture| texture.image),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        cull_mode: None,
        ..default()
    })));
}

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(PostStartup, screw_in).add_systems(
        PostUpdate,
        (approach, build, stay, ride, shine)
            .chain()
            .in_set(crate::Place),
    );
}
