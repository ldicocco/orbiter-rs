//! The lights of ships in the scene: what they shine on, and where others see them.
//!
//! New: in the original this is the work of the graphics client.
//!
//! Which lights a ship has, and which of them are on, is in `orbiter_sim::lamps`.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::ShaderType;
use bevy::render::render_resource::encase::StorageBuffer;
use bevy::render::storage::ShaderBuffer;
use bevy::shader::load_shader_library;
use orbiter_core::glam::{DQuat, DVec3};
use orbiter_core::lamps::Light;
use orbiter_sim::State;
use orbiter_sim::lamps::Lamps;
use orbiter_sim::turning::Attitude;

use crate::air::Airs;
use crate::fire::Engines;
use crate::{Eye, frame};

// ANCHOR: beam
/// A light for the graphics card, as `Beam` in `lamps.wesl` has it.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct Beam {
    /// Where it is, as seen from the camera, and how far it reaches.
    place: Vec4,
    /// Where it shines, and the cosine of the angle at which it ends. A lamp that shines
    /// to all sides has −1.
    direction: Vec4,
    /// How it becomes weaker, and the cosine of the angle up to which it is brightest.
    attenuation: Vec4,
    color: Vec4,
}

impl Beam {
    /// A light of a ship at this place with this attitude, at a level from 0 to 1.
    fn new(light: &Light, level: f64, place: DVec3, attitude: DQuat) -> Self {
        let color = |part: f64| (level * part) as f32;
        let [red, green, blue] = light.color.map(color);
        let (axis, cosines) = match light.cone {
            Some((axis, angles)) => (axis, angles.map(|angle| (angle / 2.0).cos())),
            None => (DVec3::Z, [-1.0; 2]),
        };
        let [bright, whole] = cosines.map(|cosine| cosine as f32);
        let falls = DVec3::from(light.attenuation).as_vec3();
        Self {
            place: frame::direction(place + attitude * light.place)
                .extend(light.range as f32),
            direction: frame::direction(attitude * axis).extend(whole),
            attenuation: falls.extend(bright),
            color: Vec4::new(red, green, blue, 0.0),
        }
    }
}
// ANCHOR_END: beam

// ANCHOR: shine
/// How many beams the graphics card has to think of at most.
const MOST: usize = 16;

/// Tells the graphics card which lights of ships are on, the nearest ones first.
fn shine(
    eye: Res<Eye>,
    ships: Query<(&State, &Attitude, &Lamps)>,
    engines: Engines,
    airs: Res<Airs>,
    mut is_dark: Local<bool>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
) {
    let beams = ships.iter().flat_map(|(state, attitude, lamps)| {
        let place = state.position - eye.0;
        let levels = lamps.levels(|engine| engines.level(engine));
        levels
            .filter(|(_, level)| *level > 0.0)
            .map(move |(light, level)| {
                Beam::new(light, level, place, attitude.0.attitude)
            })
    });
    let mut beams: Vec<_> = beams.collect();
    beams.sort_by(|a, b| {
        let far = |beam: &Beam| beam.place.truncate().length();
        far(a).total_cmp(&far(b))
    });
    beams.truncate(MOST);
    // Without any light nothing changes.
    if beams.is_empty() && *is_dark {
        return;
    }
    *is_dark = beams.is_empty();
    if let Some(mut buffer) = buffers.get_mut(&airs.beams) {
        *buffer = bytes(&beams);
    }
}
// ANCHOR_END: shine

/// The bytes for the graphics card, which wants at least one element. A beam that reaches
/// nothing is no light.
fn bytes(beams: &[Beam]) -> ShaderBuffer {
    let mut bytes = StorageBuffer::new(Vec::<u8>::new());
    let written = match beams {
        [] => bytes.write(&[Beam::default()]),
        beams => bytes.write(beams),
    };
    if let Err(error) = written {
        error!("{error}");
    }
    ShaderBuffer::new(bytes.into_inner(), RenderAssetUsages::RENDER_WORLD)
}

/// No light at all.
pub(crate) fn darkness() -> ShaderBuffer {
    bytes(&[])
}

pub(crate) fn plugin(app: &mut App) {
    load_shader_library!(app, "lamps.wesl");
    app.add_systems(PostUpdate, shine.in_set(crate::Place));
}

#[cfg(test)]
mod tests {
    use orbiter_core::lamps::{Lamp, Source};
    use orbiter_core::ships::delta_glider;

    use super::*;

    #[test]
    fn the_landing_light_looks_forward_and_down() {
        let glider = delta_glider(false);
        let light = glider
            .lights
            .iter()
            .find(|light| light.source == Source::Lamp(Lamp::Landing))
            .expect("a landing light");
        let beam = Beam::new(light, 1.0, DVec3::ZERO, DQuat::IDENTITY);
        // In the scene the ship looks along −z.
        let direction = beam.direction.truncate();
        assert!((direction.length() - 1.0).abs() < 1e-6);
        assert!(direction.z < -0.98 && direction.y < -0.1, "{direction}");
        // The half of 40 degrees.
        assert!((beam.direction.w.acos().to_degrees() - 20.0).abs() < 1e-3);
        assert!(beam.attenuation.w > beam.direction.w);
    }
}
