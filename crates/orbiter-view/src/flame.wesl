// Glowing gas behind an engine and around a ship that is too fast for the air.
import bevy_pbr::render::mesh_view_bindings::view;
import orbiter_view::air::{chance_at, mist, on_film, veil};

/// A corner of the box around a flame, as `Glow` in `fire.rs`. Only the corner differs.
struct Corner {
    @location(0) corner: vec3<f32>,
    /// Where it begins, seen from the camera, and its length.
    @location(1) begin: vec4<f32>,
    /// Where it goes, and its width.
    @location(2) axis: vec4<f32>,
    /// What it is, its strength, how it widens, and how clear its knots are.
    @location(3) looks: vec4<f32>,
}

struct Glow {
    @builtin(position) position: vec4<f32>,
    @location(0) place: vec3<f32>,
    @location(1) @interpolate(flat) begin: vec4<f32>,
    @location(2) @interpolate(flat) axis: vec4<f32>,
    @location(3) @interpolate(flat) looks: vec4<f32>,
    /// What the air in front of it leaves.
    @location(4) @interpolate(flat) left: vec3<f32>,
}

@vertex
fn vertex(in: Corner) -> Glow {
    let position = view.clip_from_world * vec4(in.corner, 1.0);
    let distance = max(length(in.begin.xyz), 0.01);
    let mist = mist(in.begin.xyz / distance, distance);
    let left = veil(in.begin.xyz, vec2(0.0)).left * (1.0 - mist.a);
    return Glow(position, in.corner, in.begin, in.axis, in.looks, left);
}

// ANCHOR: flame
/// The light of the gas behind a nozzle, in candela per square meter and meter. `along`
/// is the way from the nozzle, and `aside` the distance from the axis.
fn flame(along: f32, aside: f32, glow: Glow) -> vec3<f32> {
    const BRIGHT: f32 = 1.1e5;
    let width = glow.axis.w;
    let part = clamp(along / glow.begin.w, 0.0, 1.0);
    let radius = 0.5 * width + glow.looks.z * along;
    // The same gas in a wider flame is thinner.
    let thin = 0.25 * width * width / (radius * radius);
    let square = aside * aside / (radius * radius);
    let inside = 0.6 * exp(-2.0 * square) + 0.8 * exp(-10.0 * square);
    // In dense air the flame is pressed together again and again.
    let wave = cos(3.6 * along / width);
    let knots = 1.0 + glow.looks.w * wave * exp(-0.12 * along / width);
    let cool = smoothstep(0.0, 0.5, part);
    let color = mix(vec3(0.75, 0.92, 1.0), vec3(0.55, 0.3, 0.8), cool);
    return BRIGHT / width * color * inside * thin * knots * pow(1.0 - part, 1.5);
}
// ANCHOR_END: flame

// ANCHOR: plasma
/// The light of the hot air around a ship. It is a bowl in front of the ship, and a trail
/// behind it. `along` begins at the center of the ship.
fn plasma(along: f32, aside: f32, glow: Glow) -> vec3<f32> {
    const BRIGHT: f32 = 6e4;
    let strength = glow.looks.y;
    let radius = 0.35 * glow.axis.w;
    // The bowl begins in front of the ship, and becomes wider behind.
    let behind = along / radius + 1.6;
    let bowl = aside * aside / (radius * radius) - 1.4 * behind;
    let shell = exp(-bowl * bowl / 0.18) * exp(-max(behind, 0.0) * 0.45);
    let part = clamp(along / glow.begin.w, 0.0, 1.0);
    let core = exp(-2.5 * aside * aside / (radius * radius * (0.4 + part)));
    let begins = smoothstep(-0.2, 1.0, along / radius);
    let trail = 0.35 * begins * core * pow(1.0 - part, 2.0);
    let cool = vec3(1.0, 0.36, 0.16);
    let color = mix(cool, vec3(1.0, 0.8, 0.62), strength * shell);
    return BRIGHT / radius * strength * color * (shell + trail);
}
// ANCHOR_END: plasma

struct Fragment {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

// ANCHOR: fragment
/// What a flame, the front of the hot air, and a lamp are called in `Glow`. The rest is
/// the back of the hot air.
const FLAME: f32 = 0.0;
const FRONT: f32 = 1.0;
const LAMP: f32 = 3.0;

/// A lamp: white in the middle, with its color around it.
fn lamp(in: Glow) -> Fragment {
    let direction = normalize(in.place);
    let ahead = dot(in.begin.xyz, direction);
    let aside = length(in.begin.xyz - ahead * direction) / in.axis.w;
    if aside >= 1.0 {
        discard;
    }
    let glow = exp(-6.0 * aside * aside) - exp(-6.0);
    let color = in.axis.xyz * 1.2 * glow + vec3(smoothstep(0.35, 0.0, aside));
    // It is a little in front of its place, so that it does not stick in the wing.
    let place = direction * max(ahead - 0.5 * in.axis.w, 0.1);
    let on_screen = view.clip_from_world * vec4(place, 1.0);
    return Fragment(vec4(color * in.left, 0.0), on_screen.z / on_screen.w);
}

/// Adds up the light along the line of sight, as far as it is inside of the box.
@fragment
fn fragment(in: Glow) -> Fragment {
    const STEPS: f32 = 16.0;
    if in.looks.x == LAMP {
        return lamp(in);
    }
    let direction = normalize(in.place);
    let axis = in.axis.xyz;
    let is_flame = in.looks.x == FLAME;
    // The line against the axis of the flame.
    let ahead = dot(direction, axis);
    let along = -dot(in.begin.xyz, axis);
    let across = direction - ahead * axis;
    let aside = -in.begin.xyz - along * axis;
    // The far wall of the box is the one that is drawn. The near one is where the line
    // enters a round tube with the same width.
    var ways = vec2(0.0, length(in.place));
    let square = max(dot(across, across), 1e-6);
    let middle = -dot(across, aside) / square;
    let outer = 1.5 * in.axis.w + select(0.0, 1.7 * in.looks.z * in.begin.w, is_flame);
    let half = (outer * outer - dot(aside, aside)) / square + middle * middle;
    if half <= 0.0 {
        discard;
    }
    ways = vec2(max(ways.x, middle - sqrt(half)), min(ways.y, middle + sqrt(half)));
    // The ship is in the middle of the hot air. One half of it is in front of the ship.
    let center = dot(in.begin.xyz, direction);
    if in.looks.x == FRONT {
        ways.y = min(ways.y, center);
    } else if !is_flame {
        ways.x = max(ways.x, center);
    }
    if ways.y <= ways.x {
        discard;
    }

    var light = vec3(0.0);
    let step = (ways.y - ways.x) / STEPS;
    let chance = chance_at(in.position.xy);
    for (var i = 0.0; i < STEPS; i += 1.0) {
        let way = ways.x + (i + chance) * step;
        let place = along + way * ahead;
        let from_axis = length(aside + way * across);
        if is_flame && (place < 0.0 || place > in.begin.w) {
            continue;
        }
        if is_flame {
            light += step * in.looks.y * flame(place, from_axis, in);
        } else {
            light += step * plasma(place, from_axis, in);
        }
    }
    // Behind a wing one does not see it. A flame is where the line comes nearest to its
    // axis, and hot air where it begins.
    let deep = select(ways.x, middle, is_flame);
    let place = direction * clamp(deep, ways.x, ways.y);
    let on_screen = view.clip_from_world * vec4(place, 1.0);
    let color = vec4(on_film(light) * in.left, 0.0);
    return Fragment(color, on_screen.z / on_screen.w);
}
// ANCHOR_END: fragment
