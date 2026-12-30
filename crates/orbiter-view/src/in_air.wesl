// One of Bevy's own surfaces, seen through the air.
import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
};
import orbiter_view::air::seen;
import orbiter_view::lamps::lamplight;

// ANCHOR: fragment
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var surface = pbr_input_from_standard_material(in, is_front);
    let material = surface.material;
    let color = alpha_discard(material.flags, material.alpha_cutoff, material.base_color);
    surface.material.base_color = color;
    var out = FragmentOutput(color);
    if (material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        out.color = apply_pbr_lighting(surface);
        let lamps = lamplight(in.world_position.xyz, normalize(surface.world_normal));
        out.color += vec4(color.rgb * lamps, 0.0);
    }
    let light = seen(out.color.rgb, in.world_position.xyz, in.position.xy);
    out.color = main_pass_post_lighting_processing(surface, vec4(light, out.color.a));
    return out;
}
// ANCHOR_END: fragment
