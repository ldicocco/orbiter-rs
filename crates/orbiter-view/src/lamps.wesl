// The lights of ships, for every surface that they can reach.

// ANCHOR: beam
/// A light, as `Beam` in `lamps.rs` writes it down. Places are seen from the camera.
struct Beam {
    /// Where it is, and how far it reaches.
    place: vec4<f32>,
    /// Where it shines, and the cosine of the angle at which it ends.
    direction: vec4<f32>,
    /// How it becomes weaker, and the cosine of the angle up to which it is brightest.
    attenuation: vec4<f32>,
    color: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(104) var<storage, read> beams: array<Beam>;

/// The light of all lamps on a surface. The number 1 is the light of a sunny day.
fn lamplight(place: vec3<f32>, normal: vec3<f32>) -> vec3<f32> {
    var light = vec3(0.0);
    for (var i = 0u; i < arrayLength(&beams); i++) {
        let beam = beams[i];
        let way = beam.place.xyz - place;
        let distance = length(way);
        if distance >= beam.place.w {
            continue;
        }
        let to_lamp = way / max(distance, 1e-3);
        // Between the two cones the light fades.
        let inside = dot(-to_lamp, beam.direction.xyz);
        let cone = smoothstep(beam.direction.w, beam.attenuation.w + 1e-4, inside);
        let falls = dot(beam.attenuation.xyz, vec3(1.0, distance, distance * distance));
        // More than daylight would only be white.
        let strength = min(1.0 / max(falls, 1e-6), 1.0) * cone;
        light += beam.color.rgb * strength * max(dot(normal, to_lamp), 0.0);
    }
    return light;
}
// ANCHOR_END: beam
