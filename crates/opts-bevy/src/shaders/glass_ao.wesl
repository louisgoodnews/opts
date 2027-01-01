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
// OPTS-142: light-map emission. `glass_light.x` is the driver's factor times its gain; the light map
// is the base material's emissive texture, which the base colour does not carry for a light-mapped part.
@group(constants::MATERIAL_BIND_GROUP) @binding(121) var<uniform> glass_light: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(122) var glass_emissive: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(123) var glass_emissive_sampler: sampler;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    // OPTS-136: with the normal prepass present (AO on), Bevy takes the shading normal from the
    // opaque surface behind the pane, which lights the pane as if it were that surface. The pane
    // uses its own world normal. Without the prepass this equals the geometric normal already.
    pbr_input.N = normalize(in.world_normal);
    if (glass_ao.x > 0.5) {
        pbr_input.diffuse_occlusion = vec3<f32>(1.0);
        pbr_input.specular_occlusion = 1.0;
    }
    if (glass_light.x > 0.0) {
        let lit = textureSample(glass_emissive, glass_emissive_sampler, in.uv).rgb * glass_light.x;
        pbr_input.material.emissive = vec4<f32>(pbr_input.material.emissive.rgb + lit, pbr_input.material.emissive.a);
    }
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
