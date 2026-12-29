// The light on a globe, or on the rings around it.
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_render::maths::PI;

// ANCHOR: light
/// The same as `Light` in `globes.rs`. Lengths are in radii of the body.
struct Light {
    sun: vec4<f32>,
    shades: array<vec4<f32>, 4>,
    color: vec3<f32>,
    illuminance: f32,
    axis: vec3<f32>,
    glow: f32,
    edges: vec2<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> light: Light;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var map_sampler: sampler;
// ANCHOR_END: light

/// No color of a picture is brighter than this. White is 1.
const BRIGHTEST: f32 = 400.0;

// ANCHOR: left
/// The angle from the center of a ball to its edge, as seen from a place at this distance.
fn angular_radius(radius: f32, distance: f32) -> f32 {
    return asin(min(radius / distance, 1.0));
}

/// The area that a line cuts off from a disk. The line is `middle` away from its center, and
/// `half_chord` is half of its length inside the disk.
fn segment(radius: f32, middle: f32, half_chord: f32) -> f32 {
    return radius * radius * atan2(half_chord, middle) - middle * half_chord;
}

/// The part of the Sun that a ball in front of it covers: `covered` in sunlight.rs, in radii
/// of the Sun's disk, and with an arc tangent, which keeps its digits in an f32.
fn covered(apart: f32, front: f32) -> f32 {
    if apart >= 1.0 + front {
        return 0.0;
    }
    if apart <= abs(front - 1.0) {
        return min(front * front, 1.0);
    }
    let middle = (apart * apart + 1.0 - front * front) / (2.0 * apart);
    let half_chord = sqrt(max(1.0 - middle * middle, 0.0));
    let both = segment(1.0, middle, half_chord)
        + segment(front, apart - middle, half_chord);
    return both / PI;
}

/// The part of the sunlight that a ball leaves.
fn left_by(ball: vec4<f32>, place: vec3<f32>) -> f32 {
    let to_ball = ball.xyz - place;
    let to_sun = light.sun.xyz - place;
    let apart = atan2(length(cross(to_ball, to_sun)), dot(to_ball, to_sun));
    let front = angular_radius(ball.w, length(to_ball));
    let behind = angular_radius(light.sun.w, length(to_sun));
    return 1.0 - covered(apart / behind, front / behind);
}
// ANCHOR_END: left

// ANCHOR: fragment
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let texel = textureSample(map, map_sampler, in.uv);
    let color = light.color * texel.rgb;
    if light.glow > 0.0 {
        return vec4(min(color * light.glow * view.exposure, vec3(BRIGHTEST)), 1.0);
    }

    // The mesh has the direction from the center as its normal.
    let vertical = normalize(in.world_normal);
    let place = vertical * mix(light.edges.x, light.edges.y, in.uv.y);
    let to_sun = normalize(light.sun.xyz - place);
    var lit = max(dot(vertical, to_sun), 0.0);
    if light.edges.x != light.edges.y {
        // Rings are a cloud of ice. It is brighter on the side of the Sun, and some of the
        // light comes through.
        let to_camera = view.world_position - in.world_position.xyz;
        let same_side = dot(light.axis, to_sun) * dot(light.axis, to_camera) > 0.0;
        lit = select(0.3, 1.0, same_side);
    }
    for (var i = 0; i < 4; i++) {
        if light.shades[i].w > 0.0 {
            lit *= left_by(light.shades[i], place);
        }
    }
    let luminance = color * light.illuminance * lit / PI;
    return vec4(luminance * view.exposure, texel.a);
}
// ANCHOR_END: fragment
