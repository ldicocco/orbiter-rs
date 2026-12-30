// The light in the air, for every surface that has some air in front of it. The
// formulas are those of `skylight.rs` in `orbiter-core`, which also computes the
// tables.
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_render::maths::PI;
import orbiter_view::eclipse::left_by;

// ANCHOR: skies
/// The same as `Part` in `skylight.rs`. If `half` is 0, it thins out with the height
/// `middle`.
struct Part {
    scattering: vec3<f32>,
    middle: f32,
    extinction: vec3<f32>,
    half: f32,
    forward: vec3<f32>,
}

/// The air of a planet, as `air.rs` writes it down. Lengths are in meters.
struct Air {
    /// The center of the planet as seen from the camera.
    center: vec3<f32>,
    radius: f32,
    /// The direction from the center to the camera, and the altitude of the camera.
    up: vec3<f32>,
    altitude: f32,
    /// The direction to the Sun, and how large the Sun is, as an angle.
    to_sun: vec3<f32>,
    sun_size: f32,
    /// The light of the Sun above the air, in lux.
    illuminance: f32,
    top: f32,
    parts: array<Part, 3>,
    /// What casts a shadow on this planet. Lengths are in its radii.
    sun: vec4<f32>,
    shades: array<vec4<f32>, 4>,
    mist: Mist,
}

/// The white around a camera inside a cloud.
struct Mist {
    light: vec3<f32>,
    dense: f32,
    bottom: f32,
    top: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<storage, read> airs: array<Air>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var rays: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var glows: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var tables: sampler;
// ANCHOR_END: skies

/// What the air puts between the camera and a place, as `Veil` in `tables.rs`. The
/// light is in candela per square meter.
struct Veil {
    light: vec3<f32>,
    left: vec3<f32>,
}

// ANCHOR: look_up
/// The place of an entry of a table on its picture: the first and the last one are half a
/// point away from the edges.
fn on_picture(place: vec2<f32>, size: vec2<f32>) -> vec2<f32> {
    return (clamp(place, vec2(0.0), vec2(1.0)) * (size - 1.0) + 0.5) / size;
}

/// The part of the light from space that arrives at an altitude, from a direction with
/// this cosine of the angle from the vertical.
fn ray(i: u32, altitude: f32, up: f32) -> vec3<f32> {
    let radius = airs[i].radius;
    let top = airs[i].top;
    let high = clamp(altitude, 0.0, top);
    let from_center = radius + high;
    // The ways along the horizon from the ground to here, and to the top.
    let here = sqrt(high * (2.0 * radius + high));
    let all = sqrt(top * (2.0 * radius + top));
    let middle = from_center * up;
    let way = sqrt(max(middle * middle + all * all - here * here, 0.0)) - middle;
    let shortest = top - high;
    let place = vec2((way - shortest) / (here + all - shortest), here / all);
    let size = vec2<f32>(textureDimensions(rays));
    return textureSampleLevel(rays, tables, on_picture(place, size), i, 0.0).rgb;
}

/// An entry of the tables that depend on the height of the Sun and on the altitude.
fn glow(layer: u32, altitude: f32, top: f32, sun_up: f32) -> vec3<f32> {
    let sun = sqrt(abs(sun_up)) * sign(sun_up);
    let place = vec2(0.5 + 0.5 * sun, sqrt(clamp(altitude / top, 0.0, 1.0)));
    let size = vec2<f32>(textureDimensions(glows));
    return textureSampleLevel(glows, tables, on_picture(place, size), layer, 0.0).rgb;
}

/// The part of the sunlight that arrives, also while the Sun rises or sets.
fn sunlight(i: u32, altitude: f32, sun_up: f32) -> vec3<f32> {
    let radius = airs[i].radius;
    let high = max(altitude, 0.0);
    let horizon = -sqrt(high * (2.0 * radius + high)) / (radius + high);
    let size = airs[i].sun_size;
    let risen = smoothstep(-size, size, sun_up - horizon);
    return risen * ray(i, high, sun_up);
}
// ANCHOR_END: look_up

/// The part of the Sun that other planets and moons leave at a place, seen from the
/// center.
fn uncovered(i: u32, place: vec3<f32>) -> f32 {
    var left = 1.0;
    for (var ball = 0; ball < 4; ball++) {
        if airs[i].shades[ball].w > 0.0 {
            left *= left_by(airs[i].shades[ball], airs[i].sun, place / airs[i].radius);
        }
    }
    return left;
}

// ANCHOR: march
/// `phase` in `skylight.rs`.
fn phase(forward: vec3<f32>, cosine: f32) -> vec3<f32> {
    let square = forward * forward;
    let ahead = pow(1.0 + square - 2.0 * cosine * forward, vec3(1.5));
    let sides = 3.0 / (8.0 * PI) * (1.0 + cosine * cosine);
    return sides * (1.0 - square) / ((2.0 + square) * ahead);
}

fn density(part: Part, altitude: f32) -> f32 {
    if part.half > 0.0 {
        return max(1.0 - abs(altitude - part.middle) / part.half, 0.0);
    }
    return exp(-altitude / part.middle);
}

/// The fewest steps along a line of sight, and the most.
const STEPS: vec2<f32> = vec2(3.0, 8.0);

/// Adds up the light between two places on a line of sight through one atmosphere:
/// `march` in `tables.rs`. `chance` is a number from 0 to 1, different for neighboring
/// points of the picture. It moves the borders between the steps, so that nobody sees them.
fn march(
    i: u32,
    direction: vec3<f32>,
    begin: f32,
    end: f32,
    chance: f32,
) -> Veil {
    let radius = airs[i].radius;
    let center = airs[i].center;
    let top = airs[i].top;
    let to_sun = airs[i].to_sun;
    let parts = airs[i].parts;
    // The place where the line comes nearest to the center.
    let nearest = dot(center, direction);
    let altitude = select(airs[i].altitude, top, begin > 0.0);
    let from_center = radius + altitude;
    let up = (begin - nearest) / from_center;
    let ahead = dot(to_sun, direction);
    let sun_up = (begin * ahead - dot(center, to_sun)) / from_center;
    let phases = array(
        phase(parts[0].forward, ahead),
        phase(parts[1].forward, ahead),
        phase(parts[2].forward, ahead),
    );
    let all = end - begin;
    // Without the square of the radius, in which the small altitude would drown.
    let above = altitude * (2.0 * radius + altitude);
    // Short steps where the air is thick: around the lowest place of the line.
    let lowest = clamp(-from_center * up, 0.0, all);
    let before = sqrt(lowest);
    let roots = before + sqrt(all - lowest);
    // On a short way the air is everywhere the same. A line that comes down and goes up
    // again gets up to twice as many steps.
    let few = clamp(20.0 * sqrt(all / top), STEPS.x, STEPS.y);
    let steps = ceil(few * roots * roots / all);
    let is_shaded = airs[i].shades[0].w > 0.0;

    var light = vec3(0.0);
    var left = vec3(1.0);
    var begin_root = -before;
    var begin_way = 0.0;
    for (var step = 1.0; step <= steps + 1.0; step += 1.0) {
        let end_root = clamp((step - chance) / steps, 0.0, 1.0) * roots - before;
        let end_way = lowest + end_root * abs(end_root);
        let middle = 0.5 * (begin_root + end_root);
        let way = lowest + middle * abs(middle);
        let square = above + way * (2.0 * from_center * up + way);
        let high = square / (sqrt(radius * radius + square) + radius);
        let sun_here = (from_center * sun_up + way * ahead) / (radius + high);

        var direct = sunlight(i, high, sun_here);
        if is_shaded {
            direct *= uncovered(i, (begin + way) * direction - center);
        }
        let echo = glow(2 * i, high, top, sun_here);
        var lost = vec3(1e-20);
        var source = vec3(0.0);
        for (var part = 0; part < 3; part++) {
            let dense = density(parts[part], high);
            lost += dense * parts[part].extinction;
            source += dense * parts[part].scattering * (direct * phases[part] + echo);
        }
        let through = exp(-lost * (end_way - begin_way));
        light += left * source * (1.0 - through) / lost;
        left *= through;
        begin_root = end_root;
        begin_way = end_way;
    }
    return Veil(light * airs[i].illuminance, left);
}
// ANCHOR_END: march

/// The ways at which a line of sight enters and leaves an atmosphere. If the second one
/// is not larger than the first, it misses it.
fn inside(i: u32, direction: vec3<f32>) -> vec2<f32> {
    let center = airs[i].center;
    let nearest = dot(center, direction);
    let aside = cross(center, direction);
    let outer = airs[i].radius + airs[i].top;
    let square = outer * outer - dot(aside, aside);
    if airs[i].top <= 0.0 || square <= 0.0 || nearest + sqrt(square) <= 0.0 {
        return vec2(0.0);
    }
    return vec2(max(nearest - sqrt(square), 0.0), nearest + sqrt(square));
}

/// The part of the light from beyond an atmosphere that is left.
fn left_behind(i: u32, direction: vec3<f32>, begin: f32) -> vec3<f32> {
    let altitude = select(airs[i].altitude, airs[i].top, begin > 0.0);
    let up = (begin - dot(airs[i].center, direction)) / (airs[i].radius + altitude);
    return ray(i, altitude, up);
}

/// The part that all atmospheres leave of the light of a star.
fn left_from(direction: vec3<f32>) -> vec3<f32> {
    var left = vec3(1.0);
    for (var i = 0u; i < arrayLength(&airs); i++) {
        let ways = inside(i, direction);
        if ways.y > ways.x {
            left *= left_behind(i, direction, ways.x);
        }
    }
    return left;
}

/// A pattern in which neighboring points are as different as possible (Jimenez, 2014).
fn chance_at(point: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(point, vec2(0.06711056, 0.00583715))));
}

// ANCHOR: mist
/// The color and the opacity of the cloud around the camera, if there is one.
fn mist(direction: vec3<f32>, distance: f32) -> vec4<f32> {
    var all = vec4(0.0);
    for (var i = 0u; i < arrayLength(&airs); i++) {
        let mist = airs[i].mist;
        let altitude = airs[i].altitude;
        if mist.dense <= 0.0 {
            continue;
        }
        // The way out: through the top or through the bottom.
        let rising = dot(airs[i].up, direction);
        let side = select(altitude - mist.bottom, mist.top - altitude, rising > 0.0);
        let way = min(distance, side / max(abs(rising), 1e-3));
        let opacity = 1.0 - exp(-mist.dense * way);
        all = vec4(on_film(mist.light * airs[i].illuminance) * opacity, opacity);
    }
    return all;
}
// ANCHOR_END: mist

// ANCHOR: veil
/// What all atmospheres put between the camera and a place in the scene.
///
/// The shell of a planet adds the light of the air in front of everything that is
/// behind the shell. So such a place loses light here, but gets none.
fn veil(place: vec3<f32>, point: vec2<f32>) -> Veil {
    let distance = length(place);
    let direction = place / distance;
    var all = Veil(vec3(0.0), vec3(1.0));
    for (var i = 0u; i < arrayLength(&airs); i++) {
        let ways = inside(i, direction);
        if ways.y <= ways.x || distance <= ways.x {
            continue;
        }
        if distance >= ways.y {
            all.left *= left_behind(i, direction, ways.x);
        } else {
            let one = march(i, direction, ways.x, distance, chance_at(point));
            all.light += one.light;
            all.left *= one.left;
        }
    }
    return all;
}

/// A light for the picture. What is too bright for it becomes white, and not yellow, as
/// on a film.
fn on_film(light: vec3<f32>) -> vec3<f32> {
    /// Up to here nothing changes.
    const FAITHFUL: f32 = 0.7;
    let color = light * view.exposure;
    let peak = max(color.r, max(color.g, color.b));
    if peak <= FAITHFUL {
        return color;
    }
    let rest = 1.0 - FAITHFUL;
    let bright = 1.0 - rest * rest / (peak - FAITHFUL + rest);
    let faded = (peak - bright) / (peak - bright + 6.0);
    return mix(color * bright / peak, vec3(bright), faded);
}

/// The colors of a surface as the camera sees them through the air.
fn seen(color: vec3<f32>, place: vec3<f32>, point: vec2<f32>) -> vec3<f32> {
    let way = place - view.world_position;
    let veil = veil(way, point);
    let light = color * veil.left + on_film(veil.light);
    let mist = mist(normalize(way), length(way));
    return light * (1.0 - mist.a) + mist.rgb;
}
// ANCHOR_END: veil
