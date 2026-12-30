// The light on the ground of a planet.
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{lights, view};
import bevy_pbr::render::shadows::fetch_directional_shadow;
import bevy_render::maths::PI;
import orbiter_view::air::{glow, on_film, seen, sunlight};
import orbiter_view::cover::{Ceiling, crossing, opacity};
import orbiter_view::eclipse::{bent_by, left_by};
import orbiter_view::globe::Light;
import orbiter_view::lamps::lamplight;

// ANCHOR: country
/// The same as `Country` in `terrain.rs`.
struct Country {
    light: Light,
    /// The clouds above.
    ceiling: Ceiling,
    /// The center of the planet as seen from the camera, in meters.
    center: vec3<f32>,
    /// Its radius, in meters.
    radius: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> country: Country;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var picture_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var cities: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var cities_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var grain: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var grain_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var<uniform> repeats: f32;
@group(constants::MATERIAL_BIND_GROUP) @binding(8) var clouds: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(9) var clouds_sampler: sampler;
// ANCHOR_END: country

// ANCHOR: glitter
/// The mean square of the slope of the waves in a wind of 5 m/s (Cox and Munk, 1954).
const WAVES: f32 = 0.003 + 0.00512 * 5.0;

/// The part of the sunlight that the waves of the sea throw into a direction, per
/// steradian. All directions have the length 1.
fn glitter(up: vec3<f32>, to_sun: vec3<f32>, to_eye: vec3<f32>) -> f32 {
    // Only the faces of the waves that look to the middle between the two are bright.
    let middle = normalize(to_sun + to_eye);
    let upright = max(dot(up, middle), 0.01);
    let slope = 1.0 / (upright * upright) - 1.0;
    let faces = exp(-slope / WAVES) / (PI * WAVES * pow(upright, 4.0));
    // Water throws back 2 percent of the light that comes from above, and all of the
    // light that comes from the side.
    let reflected = 0.02 + 0.98 * pow(1.0 - max(dot(to_eye, middle), 0.0), 5.0);
    return faces * reflected / (4.0 * max(dot(up, to_eye), 0.05));
}
// ANCHOR_END: glitter

// ANCHOR: ships
/// Whether a ship or a building stands between a place and the Sun: 0 in its shadow.
fn left_by_ships(place: vec4<f32>, slope: vec3<f32>, point: vec2<f32>) -> f32 {
    if lights.n_directional_lights == 0u {
        return 1.0;
    }
    // Bevy has drawn the scene as the Sun sees it, in several sizes. Which one is right
    // for this place depends on how far it is in front of the camera.
    let forward = view.view_from_world * place;
    return fetch_directional_shadow(0u, place, slope, forward.z, point);
}
// ANCHOR_END: ships

// ANCHOR: fragment
@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let light = country.light;
    let texel = textureSample(picture, picture_sampler, in.uv);
    let lamps = textureSample(cities, cities_sampler, in.uv).rgb;

    let place = (in.world_position.xyz - country.center) / country.radius;
    let up = normalize(place);
    let to_sun = normalize(light.sun.xyz - place);
    let to_eye = normalize(view.world_position - in.world_position.xyz);

    // The Sun has to be above the horizon, and in front of the slope.
    let sun_up = dot(up, to_sun);
    var day = vec3(smoothstep(-0.005, 0.005, sun_up));
    var sky = vec3(0.0);
    if light.air >= 0 {
        let air = u32(light.air);
        let altitude = length(in.world_position.xyz - country.center) - country.radius;
        day = sunlight(air, altitude, sun_up);
        sky = glow(2 * air + 1, 0.0, 1.0, sun_up);
    }
    let unshaded = day;
    for (var i = 0; i < 4; i++) {
        if light.shades[i].w > 0.0 {
            day *= left_by(light.shades[i], light.sun, place);
        }
    }
    if light.shades[0].w > 0.0 {
        day += unshaded * bent_by(light.shades[0], light.sun, place, light.embers);
    }
    let ceiling = country.ceiling;
    if ceiling.through >= 0.0 && length(place) < 1.0 + ceiling.height {
        // A ray of the Sun comes through a hole in the clouds or not. What the clouds
        // take away arrives from the whole sky, as far as it comes through.
        let distance = length(in.world_position.xyz - view.world_position) / country.radius;
        let toward_sun = crossing(ceiling.height, place, to_sun);
        let cover = opacity(
            ceiling, toward_sun, distance, clouds, clouds_sampler, grain, grain_sampler,
        );
        let above = up * (1.0 + ceiling.height);
        let wide = 20.0 * ceiling.height;
        let gray = opacity(
            ceiling, above, wide, clouds, clouds_sampler, grain, grain_sampler,
        );
        sky = mix(sky, ceiling.through * (max(sun_up, 0.0) * day + sky), gray);
        day *= 1.0 - cover;
    }
    // Spots of some meters and of some hundred, which no satellite has seen. In the
    // distance the smaller copies of the pattern are gray, and it disappears by itself.
    let near = textureSample(grain, grain_sampler, in.uv * repeats).r;
    let far = textureSample(grain, grain_sampler, in.uv * repeats / 16.0).r;
    let spots = 1.0 + 0.9 * (near - 0.5) + 0.5 * (far - 0.5);

    let slope = normalize(in.world_normal);
    day *= left_by_ships(in.world_position, slope, in.position.xy);
    // The opacity of the picture says where the sea is.
    let sea = texel.a;
    let ground = texel.rgb * mix(spots, 1.0, 0.7 * sea) / PI;
    let surface = mix(slope, up, sea);
    // A steep slope sees less of the sky.
    let open = 0.5 + 0.5 * dot(surface, up);
    let facing = max(dot(surface, to_sun), 0.0) * day + open * sky;
    let mirrored = sea * glitter(up, to_sun, to_eye) * day;

    // The camera is set for daylight, in which no lamp of a city would be visible.
    let night = 1.0 - smoothstep(-0.1, 0.05, sun_up);
    let color = light.illuminance * ground * facing * view.exposure
        + on_film(light.illuminance * mirrored)
        + lamps * night * 0.3
        + texel.rgb * mix(spots, 0.2, sea) * lamplight(in.world_position.xyz, surface);
    return vec4(seen(color, in.world_position.xyz, in.position.xy), 1.0);
}
// ANCHOR_END: fragment
