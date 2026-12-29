// The light on a globe, or on the rings around it.
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_render::maths::PI;
import orbiter_view::air::{glow, seen, sunlight};
import orbiter_view::eclipse::{bent_by, left_by};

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
    rings: vec2<f32>,
    embers: array<vec4<f32>, 16>,
    /// The number of its air, or -1.
    air: i32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> light: Light;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var map_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var bands: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var bands_sampler: sampler;
// ANCHOR_END: light

/// No color of a picture is brighter than this. White is 1.
const BRIGHTEST: f32 = 400.0;

// ANCHOR: rings
/// The part of the sunlight that the rings of the planet leave.
fn left_by_rings(place: vec3<f32>, to_sun: vec3<f32>) -> f32 {
    // Where the ray goes through the plane of the rings.
    let rising = dot(light.axis, to_sun);
    let way = -dot(light.axis, place) / rising;
    let distance = length(place + way * to_sun);
    let across = (light.rings.x - distance) / (light.rings.x - light.rings.y);
    if light.rings.x <= 0.0 || way <= 0.0 || across < 0.0 || across > 1.0 {
        return 1.0;
    }
    let opacity = textureSampleLevel(bands, bands_sampler, vec2(0.5, across), 0.0).a;
    // A ray at a small angle has a longer way through the ice.
    return pow(1.0 - opacity, 1.0 / max(abs(rising), 0.01));
}
// ANCHOR_END: rings

// ANCHOR: fragment
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let texel = textureSample(map, map_sampler, in.uv);
    let color = light.color * texel.rgb;
    let scene = in.world_position.xyz;
    let point = in.position.xy;
    if light.glow > 0.0 {
        let glowing = min(color * light.glow * view.exposure, vec3(BRIGHTEST));
        return vec4(seen(glowing, scene, point), 1.0);
    }

    // The mesh has the direction from the center as its normal.
    let vertical = normalize(in.world_normal);
    let place = vertical * mix(light.edges.x, light.edges.y, in.uv.y);
    let to_sun = normalize(light.sun.xyz - place);
    var lit = vec3(max(dot(vertical, to_sun), 0.0));
    if light.air >= 0 {
        // The Sun through the air, and the light of the sky.
        let air = u32(light.air);
        let sun_up = dot(vertical, to_sun);
        lit = lit * sunlight(air, 0.0, sun_up) + glow(2 * air + 1, 0.0, 1.0, sun_up);
    }
    if light.edges.x != light.edges.y {
        // Rings are a cloud of ice. It is brighter on the side of the Sun, and some of
        // the light comes through.
        let to_camera = view.world_position - in.world_position.xyz;
        let same_side = dot(light.axis, to_sun) * dot(light.axis, to_camera) > 0.0;
        lit = vec3(select(0.3, 1.0, same_side));
    }
    let unshaded = lit;
    for (var i = 0; i < 4; i++) {
        if light.shades[i].w > 0.0 {
            lit *= left_by(light.shades[i], light.sun, place);
        }
    }
    if light.shades[0].w > 0.0 {
        lit += unshaded * bent_by(light.shades[0], light.sun, place, light.embers);
    }
    lit *= left_by_rings(place, to_sun);
    let luminance = color * light.illuminance * lit / PI;
    return vec4(seen(luminance * view.exposure, scene, point), texel.a);
}
// ANCHOR_END: fragment
