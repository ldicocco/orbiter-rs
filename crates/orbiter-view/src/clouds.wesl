// A layer of clouds, seen from above, from below and from the side.
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_render::maths::PI;
import orbiter_view::air::{glow, on_film, phase, seen, sunlight};
import orbiter_view::cover::{Ceiling, opacity};
import orbiter_view::eclipse::left_by;
import orbiter_view::globe::Light;

// ANCHOR: layer
/// The same as `CloudLayer` in `clouds.rs`.
struct CloudLayer {
    light: Light,
    ceiling: Ceiling,
    /// The center of the planet as seen from the camera, in meters.
    center: vec3<f32>,
    radius: f32,
    /// The direction from the center to the camera, and the altitude of the camera.
    up: vec3<f32>,
    altitude: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> layer: CloudLayer;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var map_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var colors: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var colors_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var grain: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var grain_sampler: sampler;
// ANCHOR_END: layer

// ANCHOR: ways
/// The ways along a line of sight to the layer, first on its upper and then on its lower
/// side. A way of 0 means that the line does not come there.
fn ways(direction: vec3<f32>) -> vec2<f32> {
    let height = layer.ceiling.height * layer.radius;
    let from_center = layer.radius + layer.altitude;
    let along = from_center * dot(layer.up, direction);
    // Twice the theorem of Pythagoras, without the square of the radius.
    let above_ground = layer.altitude * (from_center + layer.radius);
    let above_clouds = (layer.altitude - height) * (from_center + layer.radius + height);
    let square = along * along - above_clouds;
    if square <= 0.0 {
        return vec2(0.0);
    }
    let root = sqrt(square);
    let hits_ground = along < 0.0 && along * along > above_ground;
    // Of the two solutions, the one without a difference of equal numbers.
    let comes_down = along < 0.0 && above_clouds > 0.0;
    let first = select(0.0, above_clouds / (root - along), comes_down);
    let second = select(root - along, -above_clouds / (root + along), along > 0.0);
    return vec2(first, select(second, 0.0, hits_ground));
}
// ANCHOR_END: ways

// ANCHOR: side
/// One side of the layer: its color as the camera sees it, and its opacity.
fn side(way: f32, direction: vec3<f32>, point: vec2<f32>, is_upper: bool) -> vec4<f32> {
    let light = layer.light;
    let ceiling = layer.ceiling;
    let place = (direction * way - layer.center) / layer.radius;
    let up = normalize(place);
    let to_sun = normalize(light.sun.xyz - place);
    let sun_up = dot(up, to_sun);
    // At a small angle, a point of the picture covers a long piece of the layer.
    let distance = way / layer.radius / sqrt(max(abs(dot(up, direction)), 0.01));
    let dense = opacity(ceiling, place, distance, map, map_sampler, grain, grain_sampler);
    if dense <= 0.002 {
        return vec4(0.0);
    }

    var day = vec3(smoothstep(-0.05, 0.05, sun_up));
    var sky = vec3(0.0);
    if light.air >= 0 {
        let air = u32(light.air);
        let height = ceiling.height * layer.radius;
        day = sunlight(air, height, sun_up);
        sky = glow(2 * air + 1, 0.0, 1.0, sun_up);
    }
    for (var i = 0; i < 4; i++) {
        if light.shades[i].w > 0.0 {
            day *= left_by(light.shades[i], light.sun, place);
        }
    }
    // Clouds have hills. Where it is thicker toward the Sun, a hill casts its shadow.
    let toward_sun = place + to_sun * 1.5 * ceiling.pixel;
    let hill =
        opacity(ceiling, toward_sun, distance, map, map_sampler, grain, grain_sampler);
    let relief = clamp(1.0 + 1.2 * (dense - hill), 0.3, 1.6);

    let falling = (0.1 + 0.9 * max(sun_up, 0.0)) * day * relief + sky;
    var bright = falling * select(max(ceiling.through, 0.2), 0.8, is_upper) / PI;
    // Thin clouds in front of the Sun shine.
    bright += day * phase(vec3(0.8), dot(to_sun, direction)) * (1.0 - dense);
    let on_map = normalize(ceiling.turn * place);
    let longitude = atan2(on_map.z, on_map.x);
    let where_ = vec2(0.5 + longitude / (2.0 * PI), 0.5 - asin(on_map.y) / PI);
    let color = textureSampleLevel(colors, colors_sampler, where_, 0.0).rgb;
    let luminance = on_film(color * light.illuminance * bright);
    return vec4(seen(luminance, view.world_position + direction * way, point), dense);
}
// ANCHOR_END: side

// ANCHOR: fragment
struct Layer {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

@fragment
fn fragment(in: VertexOutput) -> Layer {
    let direction = normalize(in.world_position.xyz - view.world_position);
    let ways = ways(direction);
    var color = vec4(0.0);
    var nearest = 0.0;
    if ways.y > 0.0 {
        color = side(ways.y, direction, in.position.xy, false);
        nearest = ways.y;
    }
    if ways.x > 0.0 {
        // The upper side is in front of the lower one.
        let front = side(ways.x, direction, in.position.xy, true);
        let opacity = front.a + color.a * (1.0 - front.a);
        let both = front.rgb * front.a + color.rgb * color.a * (1.0 - front.a);
        color = vec4(both / max(opacity, 1e-4), opacity);
        nearest = ways.x;
    }
    if color.a <= 0.0 {
        discard;
    }
    // Mountains and ships can be in front of a cloud or behind it.
    let place = view.world_position + direction * nearest;
    let on_screen = view.clip_from_world * vec4(place, 1.0);
    return Layer(color, on_screen.z / on_screen.w);
}
// ANCHOR_END: fragment
