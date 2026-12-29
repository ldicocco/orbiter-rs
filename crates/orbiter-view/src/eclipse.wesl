// The part of the Sun that a ball in front of it leaves.
import bevy_render::maths::PI;

// ANCHOR: left
/// The angle from the center of a ball to its edge, as seen from a place at this
/// distance.
fn angular_radius(radius: f32, distance: f32) -> f32 {
    return asin(min(radius / distance, 1.0));
}

/// The area that a line cuts off from a disk. The line is `middle` away from its
/// center, and `half_chord` is half of its length inside the disk.
fn segment(radius: f32, middle: f32, half_chord: f32) -> f32 {
    return radius * radius * atan2(half_chord, middle) - middle * half_chord;
}

/// The part of the Sun that a ball in front of it covers: `covered` in sunlight.rs, in
/// radii of the Sun's disk, and with an arc tangent, which keeps its digits in an f32.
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
fn left_by(ball: vec4<f32>, sun: vec4<f32>, place: vec3<f32>) -> f32 {
    let to_ball = ball.xyz - place;
    let to_sun = sun.xyz - place;
    let apart = atan2(length(cross(to_ball, to_sun)), dot(to_ball, to_sun));
    let front = angular_radius(ball.w, length(to_ball));
    let behind = angular_radius(sun.w, length(to_sun));
    return 1.0 - covered(apart / behind, front / behind);
}
// ANCHOR_END: left

// ANCHOR: embers
/// The part of the sunlight that the air of a ball bends into its shadow. The colors go
/// from the middle of the shadow to its edge.
fn bent_by(
    ball: vec4<f32>,
    sun: vec4<f32>,
    place: vec3<f32>,
    embers: array<vec4<f32>, 16>,
) -> vec3<f32> {
    let to_ball = ball.xyz - place;
    let to_sun = sun.xyz - place;
    let apart = atan2(length(cross(to_ball, to_sun)), dot(to_ball, to_sun));
    let edge = angular_radius(ball.w, length(to_ball))
        + angular_radius(sun.w, length(to_sun));
    let at = clamp(apart / edge, 0.0, 1.0) * 15.0;
    let first = u32(min(at, 14.0));
    var colors = embers;
    let color = mix(colors[first].rgb, colors[first + 1u].rgb, at - f32(first));
    return color * step(apart, edge);
}
// ANCHOR_END: embers
