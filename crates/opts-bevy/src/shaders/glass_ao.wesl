// Window glass ignores screen-space ambient occlusion (M-0175). The standard PBR input is built as
// usual, then, when the switch is on, both occlusion terms are set to 1, so the SSAO read at the
// pane (the scene behind a blended pane writes no depth) does not darken it. The rest of the
// lighting is unchanged. Glass is forward-only, so there is no prepass variant.
import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(120) var<uniform> glass_ao: vec4<f32>;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    // ISS-136: with the normal prepass present (AO on), Bevy takes the shading normal from the
    // opaque surface behind the pane, which lights the pane as if it were that surface. The pane
    // uses its own world normal. Without the prepass this equals the geometric normal already.
    pbr_input.N = normalize(in.world_normal);
    if (glass_ao.x > 0.5) {
        pbr_input.diffuse_occlusion = vec3<f32>(1.0);
        pbr_input.specular_occlusion = 1.0;
    }
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
