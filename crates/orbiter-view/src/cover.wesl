// The map of the clouds, for the clouds themselves and for their shadows.
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_render::maths::PI;

// ANCHOR: ceiling
/// The same as `Ceiling` in `clouds.rs`. Lengths are in radii of the planet.
struct Ceiling {
    /// From the axes of the scene to those of the map.
    turn: mat3x3<f32>,
    height: f32,
    /// How much light comes through a cloud, or −1 if there are no clouds.
    through: f32,
    /// The width of a pixel of the map.
    pixel: f32,
}

/// Where a ray from a place below the clouds goes through them, seen from the center of
/// the planet: `Clouds::crossing` in `clouds.rs` of `orbiter-core`.
fn crossing(height: f32, place: vec3<f32>, direction: vec3<f32>) -> vec3<f32> {
    let from_center = length(place);
    let below = (1.0 + height - from_center) * (1.0 + height + from_center);
    let along = dot(place, direction);
    let way = below / (along + sqrt(max(along * along + below, 0.0)));
    return place + direction * way;
}
// ANCHOR_END: ceiling

// ANCHOR: opacity
/// How many pixels of the map lie between two repetitions of the pattern.
const SPAN: f32 = 16.0;

/// A pattern without a beginning or an end on a ball. It is painted onto it from three
/// sides, and every place takes most from the side that it faces.
fn spots(
    place: vec3<f32>,
    repeats: f32,
    level: f32,
    grain: texture_2d<f32>,
    grain_sampler: sampler,
) -> f32 {
    var sides = pow(abs(place), vec3(6.0));
    sides /= sides.x + sides.y + sides.z;
    let at = place * repeats;
    let x = textureSampleLevel(grain, grain_sampler, at.yz, level).r;
    let y = textureSampleLevel(grain, grain_sampler, at.zx, level).r;
    let z = textureSampleLevel(grain, grain_sampler, at.xy, level).r;
    return dot(sides, vec3(x, y, z));
}

/// How opaque the clouds are at a place of their layer, for an eye at this distance.
fn opacity(
    ceiling: Ceiling,
    place: vec3<f32>,
    distance: f32,
    map: texture_2d<f32>,
    map_sampler: sampler,
    grain: texture_2d<f32>,
    grain_sampler: sampler,
) -> f32 {
    let on_ball = normalize(ceiling.turn * place);
    let longitude = atan2(on_ball.z, on_ball.x);
    let latitude = asin(clamp(on_ball.y, -1.0, 1.0));
    let on_map = vec2(0.5 + longitude / (2.0 * PI), 0.5 - latitude / PI);
    // What a point of the picture covers there.
    let point = 2.0 * view.view_from_clip[1][1] / view.viewport.w * distance;
    let coarse = log2(max(point / ceiling.pixel, 1e-6));
    let known = textureSampleLevel(map, map_sampler, on_map, max(coarse, 0.0)).r;
    // Below the size of a pixel nobody knows how the clouds looked. They are torn, and
    // most of all at their edges.
    let repeats = 1.0 / (SPAN * ceiling.pixel);
    let level = coarse + log2(256.0 / SPAN);
    let finer = max(level + log2(9.0), 0.0);
    let large = spots(on_ball, repeats, max(level, 0.0), grain, grain_sampler);
    let small = spots(on_ball.yzx, 9.0 * repeats, finer, grain, grain_sampler);
    let torn = (large - 0.5) + 0.5 * (small - 0.5);
    return clamp(known + 2.0 * torn * known * (1.0 - known), 0.0, 1.0);
}
// ANCHOR_END: opacity
