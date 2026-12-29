//! The stars, as one mesh with a small square for each.
//!
//! New: in the original this is the work of the graphics client. The brightness and color of
//!   the stars are those of the original (`orbiter_core::stars`).

use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;
use orbiter_core::stars::{Star, StarBrightness};

use crate::frame;
use crate::globes::Pictures;

/// The points of the stars.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
struct StarMaterial {}

impl Material for StarMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://orbiter_view/stars.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://orbiter_view/stars.wesl".into()
    }

    /// Light is added to what is there.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }

    /// Farther than everything else, so that rings and other thin things are drawn over them.
    fn depth_bias(&self) -> f32 {
        f32::MIN
    }

    fn enable_shadows() -> bool {
        false
    }

    fn enable_prepass() -> bool {
        false
    }

    /// The corners of a square may come in any order.
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

// ANCHOR: mesh
/// One mesh for all stars. The four corners of a star have the same place, its direction,
/// and the graphics card moves them apart by some pixels.
fn sky(stars: &[Star], brightness: &StarBrightness) -> Mesh {
    const CORNERS: [Vec2; 4] = [
        Vec2::new(-1.0, -1.0),
        Vec2::new(1.0, -1.0),
        Vec2::new(1.0, 1.0),
        Vec2::new(-1.0, 1.0),
    ];
    // The catalogue begins with the brightest star.
    let count = stars.partition_point(|star| star.magnitude < brightness.faintest);
    let mut places = Vec::with_capacity(4 * count);
    let mut colors = Vec::with_capacity(4 * count);
    for star in &stars[..count] {
        let color = brightness.color(star).map(|part| part as f32);
        places.extend([frame::direction(star.direction); 4]);
        // The brightest stars are a little larger, because no point can be brighter than white.
        let size = 1.0 + 0.4 * (brightness.brightest - star.magnitude).max(0.0) as f32;
        colors.extend([Vec3::from(color).extend(size); 4]);
    }
    let squares = (0..count as u32)
        .flat_map(|star| [0, 1, 2, 2, 3, 0].map(|corner| 4 * star + corner));
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, CORNERS.repeat(count))
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(squares.collect()))
}
// ANCHOR_END: mesh

/// The entity with all stars.
#[derive(Component)]
pub struct Stars;

fn light_up(
    mut commands: Commands,
    pictures: Option<Res<Pictures>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StarMaterial>>,
) -> Result {
    let Some(Pictures(orbiter)) = pictures.as_deref() else {
        return Ok(());
    };
    let (_, bytes) = orbiter.read_bytes("Config/CSphere/Data/star.bin")?;
    commands.spawn((
        Stars,
        Name::new("Stars"),
        Mesh3d(meshes.add(sky(&Star::read(&bytes), &StarBrightness::default()))),
        MeshMaterial3d(materials.add(StarMaterial {})),
        // Stars are everywhere, and not where the corners of the mesh are.
        NoFrustumCulling,
    ));
    Ok(())
}

pub(crate) fn plugin(app: &mut App) {
    embedded_asset!(app, "stars.wesl");
    app.add_plugins(MaterialPlugin::<StarMaterial>::default())
        .add_systems(Startup, light_up);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_star_has_four_corners_and_a_faint_one_none() {
        let star = |magnitude| Star {
            direction: orbiter_core::glam::DVec3::Z,
            magnitude,
            spectrum: 30,
        };
        let stars = [-1.0, 3.0, 7.9, 8.0, 9.0].map(star);
        let mesh = sky(&stars, &StarBrightness::default());
        assert_eq!(mesh.count_vertices(), 3 * 4);
        assert_eq!(mesh.indices().map(|indices| indices.len()), Some(3 * 6));
    }
}
