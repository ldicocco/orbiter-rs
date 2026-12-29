// The air of a planet in front of space.
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;
import orbiter_view::air::{chance_at, inside, march, mist, on_film};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> index: u32;

// ANCHOR: fragment
/// The shell is the far side of a ball around the air. Only what is behind it is space.
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let direction = normalize(in.world_position.xyz - view.world_position);
    let ways = inside(index, direction);
    if ways.y <= ways.x {
        discard;
    }
    let veil = march(index, direction, ways.x, ways.y, chance_at(in.position.xy));
    let mist = mist(direction, ways.y);
    // Without mist the opacity is 0: the light is added to that of the stars.
    return vec4(on_film(veil.light) * (1.0 - mist.a) + mist.rgb, mist.a);
}
// ANCHOR_END: fragment
