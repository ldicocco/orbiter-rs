// Puffs of smoke and of glowing gas: round pictures that always face the camera.
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_render::maths::PI;
import orbiter_view::air::{mist, on_film, phase, veil};

/// The direction to the Sun, and its light in lux.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> sun: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var grain: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var grain_sampler: sampler;

/// A corner of a puff, as `Corner` in `fire.rs`.
struct Corner {
    @location(0) center: vec3<f32>,
    @location(1) corner: vec2<f32>,
    /// The radius, the opacity, whether it glows, and a number that makes it different
    /// from the others.
    @location(2) looks: vec4<f32>,
    /// The part of the Sun's light that arrives, and the light of the sky.
    @location(3) ray: vec3<f32>,
    @location(4) sky: vec3<f32>,
    /// The vertical, and the height of the center above the ground.
    @location(5) ground: vec4<f32>,
}

struct Spot {
    @builtin(position) position: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) way: vec3<f32>,
    @location(2) @interpolate(flat) looks: vec4<f32>,
    @location(3) @interpolate(flat) ray: vec3<f32>,
    @location(4) @interpolate(flat) sky: vec3<f32>,
    /// What the air in front of the puff leaves, and what it adds.
    @location(5) @interpolate(flat) left: vec3<f32>,
    @location(6) @interpolate(flat) added: vec3<f32>,
    /// The height above the ground, in radii of the puff.
    @location(7) height: f32,
}

// ANCHOR: vertex
@vertex
fn vertex(in: Corner) -> Spot {
    let radius = in.looks.x;
    let distance = max(length(in.center), 0.01);
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    let aside = radius * (in.corner.x * right + in.corner.y * up);
    let place = in.center + aside;
    var position = view.clip_from_world * vec4(place, 1.0);
    // The ground must not cut a puff into halves. So it counts as nearer than it is.
    let nearer = place * max(1.0 - radius / distance, 0.2);
    let front = view.clip_from_world * vec4(nearer, 1.0);
    position.z = front.z / front.w * position.w;

    let air = veil(in.center, vec2(0.0));
    let mist = mist(in.center / distance, distance);
    var looks = in.looks;
    // Nobody sees the edge of a puff that he is flying through.
    looks.y *= smoothstep(0.3, 1.0, distance / radius);
    return Spot(
        position, in.corner, place, looks, in.ray, in.sky,
        air.left * (1.0 - mist.a), on_film(air.light) * (1.0 - mist.a) + mist.rgb,
        (in.ground.w + dot(aside, in.ground.xyz)) / radius,
    );
}
// ANCHOR_END: vertex

// ANCHOR: fragment
/// The color of glowing gas, in candela per square meter.
const GLOW: vec3<f32> = vec3(7e3, 6e3, 1e4);

@fragment
fn fragment(in: Spot) -> @location(0) vec4<f32> {
    let from_center = dot(in.corner, in.corner);
    if from_center >= 1.0 {
        discard;
    }
    // Every puff takes another piece of the pattern, and turns it.
    let turn = 40.0 * in.looks.w;
    let turned = vec2(
        cos(turn) * in.corner.x - sin(turn) * in.corner.y,
        sin(turn) * in.corner.x + cos(turn) * in.corner.y,
    );
    let spots = textureSample(grain, grain_sampler, 0.12 * turned + in.looks.w).r;
    let thick = clamp(1.6 * (1.0 - from_center) - 0.9 * spots, 0.0, 1.0);
    // It becomes thin toward the ground, which would cut it off along a line.
    let opacity = in.looks.y * thick * smoothstep(0.0, 0.4, in.height);
    if in.looks.z > 0.0 {
        return vec4(on_film(GLOW * opacity) * in.left, 0.0);
    }
    // A puff is round, and the side toward the Sun is the bright one.
    let outward = vec3(in.corner, sqrt(1.0 - from_center));
    let normal = (view.world_from_view * vec4(outward, 0.0)).xyz;
    let facing = clamp(0.55 + 0.45 * dot(normal, sun.xyz), 0.0, 1.0);
    let ahead = phase(vec3(0.6), dot(sun.xyz, normalize(in.way)));
    let light = (in.ray * facing + in.sky) * 0.8 / PI + in.ray * ahead * (1.0 - thick);
    let color = on_film(sun.w * light) * in.left + in.added;
    return vec4(color * opacity, opacity);
}
// ANCHOR_END: fragment
