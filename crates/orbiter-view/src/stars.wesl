// Stars: a small round spot at an infinite distance.
import bevy_pbr::render::forward_io::Vertex;
import bevy_pbr::render::mesh_view_bindings::view;
import orbiter_view::air::left_from;

/// The part of the starlight that eyes can still see beside the light of the sky.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> visible: f32;

/// How far the edge of a spot is from its center, in points of 1/1000 of the picture's
/// height.
const SIZE: f32 = 1.7;

struct Spot {
    @builtin(position) position: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) color: vec3<f32>,
}

// ANCHOR: vertex
@vertex
fn vertex(star: Vertex) -> Spot {
    // A direction has no place, so its fourth coordinate is 0: moving the camera changes
    // nothing, and only turning it does.
    var position = view.clip_from_world * vec4(star.position, 0.0);
    // The farthest depth there is.
    position.z = 0.0;
    // Division by w comes later, so the size in the picture is multiplied by it.
    let height = view.viewport.w;
    let radius = max(SIZE * height / 1000.0, 1.5) * star.color.a;
    position += vec4(star.uv * 2.0 * radius / view.viewport.zw * position.w, 0.0, 0.0);
    // Near the horizon the air makes stars faint and red.
    let color = star.color.rgb * visible * left_from(normalize(star.position));
    return Spot(position, star.uv, color);
}

@fragment
fn fragment(spot: Spot) -> @location(0) vec4<f32> {
    let light = exp(-4.0 * dot(spot.corner, spot.corner));
    return vec4(spot.color * light, 0.0);
}
// ANCHOR_END: vertex
