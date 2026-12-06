//! Tests of the model configuration record: each field equals the value `ModelConfig::parse`
//! gives for a `model.cfg` that uses every keyword the record holds.

use super::*;

mod materials;

/// A model.cfg with every keyword the record holds (a global part and two LOD groups).
pub(super) const SAMPLE: &str = "\
[tex_detail_factor]
1.5

[texchanges]
changes.txt

[ctc]
ctc_name
ctc_tex.bmp
2

[ctctexture]
ctc_name
ctc_tex.bmp

[texttexture]
text_var
Arial
128
32
0
10
20
30

[texttexture_enh]
text_enh
Verdana
256
64
1
200
100
50
1
3

[scripttexture]
512
128

[interiorlight]
cab_light
0.7
255
200
100
1.1
2.2
3.3

[spotlight]
1
2
3
0
-1
0
255
255
200
30
20
40

[light_enh]
1
2
3
255
128
0
0.5
lamp_var

[light_enh]
1
2

[light_enh_2]
0
2
0.5
0
1
0
0
0
1
0
0
255
255
255
0.3
40
80
AI_Light
1.5
0
0
1
0.2
lamp.bmp

[smoke]
1
2
3
0
0
1
smoke_var
x
freq_var

[weird_global]
a
b

[LOD]
0.1

[mesh]
body.o3d

[viewpoint]
3

[illumination_interior]
1
2
3
4

[visible]
door_open
1

[mouseevent]
bus_doorfront0

[mesh_ident]
body_id

[animparent]
parent_id

[smoothskin]

[setbone]
bone_a
-3

[isshadow]

[matl]
tex.bmp
2

[matl_alpha]
1

[matl_change]
chg.bmp
3
chg_var

[matl_nozwrite]

[matl_nozcheck]

[matl_texadress_clamp]

[usetexttexture]
0

[usescripttexture]
1

[alphascale]
alpha_var

[texcoordtransy]
ty_var

[matl_nightmap]
night.bmp

[matl_lightmap]
light.bmp
lm_var

[matl_envmap]
env.bmp
0.5

[matl_envmap_mask]
mask.bmp

[matl_bumpmap]
bump.bmp
0.7

[matl_transmap]
trans.bmp

[matl_freetex]
free.bmp
free_var

[matl_item]

[matl]
second.bmp
5

[newanim]
origin_trans
1
2
3
origin_rot_x
10
origin_rot_y
20
origin_rot_z
30
origin_from_mesh
anim_rot
rot_var
0.5
anim_trans
trans_var
2
delay
0.1
maxspeed
5
offset
0.2
anim_val
val_var
anim_maxval
9
unknownprop

[interiorlight]
mesh_light
0.4
10
20
30
4
5
6

[spotlight]
0
0
0
0
0
1
128
128
128
9
15
25

[weird_mesh]
q

[mesh]
glass.o3d

[LOD]
0.02

[mesh]
low.o3d
";

/// The model config record of [`SAMPLE`].
pub(super) fn sample() -> (ModelConfig, ModelConfigRecord) {
    let m = ModelConfig::parse(SAMPLE).expect("sample parses");
    let r = model_config_from_model(&m);
    (m, r)
}

#[test]
fn the_bytes_and_the_parsed_model_give_the_same_record() {
    let (m, r) = sample();
    assert_eq!(model_config_from_bytes(SAMPLE.as_bytes()).unwrap(), r);
    assert_eq!(r.tex_detail_factor, m.tex_detail_factor);
}

#[test]
fn the_root_fields_equal_the_parser_values() {
    let (m, r) = sample();
    assert_eq!(r.tex_detail_factor, Some(1.5));
    assert_eq!(r.texchanges, m.texchanges);
    assert_eq!(r.warnings, m.warnings);
    assert_eq!(r.unknown_fields, m.unknown_fields);
    assert_eq!(
        r.warnings.len(),
        1,
        "the one-parameter light_enh is a warning"
    );
    assert!(r.unknown_fields.contains_key("weird_global"));
    assert_eq!(r.lods.len(), m.lods.len());
    assert_eq!(r.lods.len(), 2);
}

#[test]
fn the_texture_lists_equal_the_parser_values() {
    let (m, r) = sample();
    assert_eq!(r.ctc_schemes.len(), m.ctc_schemes.len());
    for (got, want) in r.ctc_schemes.iter().zip(&m.ctc_schemes) {
        assert_eq!(got.name, want.name);
        assert_eq!(got.texture_path, want.texture_path);
        assert_eq!(got.default_index, want.default_index);
    }
    assert_eq!(r.ctc_textures.len(), m.ctc_textures.len());
    for (got, want) in r.ctc_textures.iter().zip(&m.ctc_textures) {
        assert_eq!(got.name, want.name);
        assert_eq!(got.texture_path, want.texture_path);
    }
    assert_eq!(r.text_textures.len(), 2);
    for (got, want) in r.text_textures.iter().zip(&m.text_textures) {
        assert_eq!(got.variable, want.variable);
        assert_eq!(got.font_name, want.font_name);
        assert_eq!((got.width, got.height), (want.width, want.height));
        assert_eq!(got.full_color, want.full_color);
        assert_eq!(got.color_rgb, want.color_rgb);
        assert_eq!(got.orientation, want.orientation);
        assert_eq!(got.grid, want.grid);
    }
    assert_eq!(r.text_textures[1].orientation, Some(1));
    assert_eq!(r.script_textures.len(), 1);
    assert_eq!(
        (r.script_textures[0].width, r.script_textures[0].height),
        (m.script_textures[0].width, m.script_textures[0].height)
    );
}

#[test]
fn the_lights_and_smoke_equal_the_parser_values() {
    let (m, r) = sample();
    assert_eq!(r.interior_lights.len(), m.interior_lights.len());
    for (got, want) in r.interior_lights.iter().zip(&m.interior_lights) {
        assert_eq!(got.variable, want.variable);
        assert_eq!(got.range, want.range);
        assert_eq!(got.color_rgb, want.color_rgb);
        assert_eq!(got.pos, want.pos.to_array());
    }
    assert_eq!(r.spotlights.len(), m.spotlights.len());
    for (got, want) in r.spotlights.iter().zip(&m.spotlights) {
        assert_eq!(got.pos, want.pos.to_array());
        assert_eq!(got.dir, want.dir.to_array());
        assert_eq!(got.color_rgb, want.color_rgb);
        assert_eq!(got.range, want.range);
        assert_eq!(got.inner_cone, want.inner_cone);
        assert_eq!(got.outer_cone, want.outer_cone);
    }
    assert_eq!(r.lights.len(), m.lights.len());
    assert_eq!(r.lights.len(), 2);
    for (got, want) in r.lights.iter().zip(&m.lights) {
        assert_eq!(got.position, want.position.to_array());
        assert_eq!(got.direction, want.direction.to_array());
        assert_eq!(got.color, want.color);
        assert_eq!(got.size_m, want.size_m);
        assert_eq!(got.variable, want.variable);
        assert_eq!(got.factor, want.factor);
        assert_eq!(got.omni, want.omni);
        assert_eq!(got.cone_inner_deg, want.cone_inner_deg);
        assert_eq!(got.cone_outer_deg, want.cone_outer_deg);
        assert_eq!(got.time_const_s, want.time_const_s);
        assert_eq!(got.volumetric_cone, want.volumetric_cone);
        assert_eq!(got.bitmap, want.bitmap);
        assert_eq!(got.after_mesh, want.after_mesh);
        assert_eq!(got.lod_threshold, want.lod_threshold);
    }
    assert_eq!(r.smokes.len(), m.smokes.len());
    assert_eq!(r.smokes.len(), 1);
    assert_eq!(r.smokes[0].pos, m.smokes[0].pos.to_array());
    assert_eq!(r.smokes[0].dir, m.smokes[0].dir.to_array());
    assert_eq!(r.smokes[0].variable, m.smokes[0].variable);
    assert_eq!(r.smokes[0].freq_variable, m.smokes[0].freq_variable);
}

#[test]
fn the_lod_groups_and_meshes_equal_the_parser_values() {
    let (m, r) = sample();
    for (lg, lw) in r.lods.iter().zip(&m.lods) {
        assert_eq!(lg.threshold, lw.threshold);
        assert_eq!(lg.meshes.len(), lw.meshes.len());
        for (g, w) in lg.meshes.iter().zip(&lw.meshes) {
            materials::same_mesh(g, w);
        }
    }
    let detail = r.detail_lod().expect("a detail group");
    let want = m.detail_lod().expect("a detail group");
    assert_eq!(detail.threshold, want.threshold);
    assert_eq!(detail.meshes.len(), want.meshes.len());
    assert_eq!(r.total_mesh_count(), m.total_mesh_count());
    let first = &r.lods[0].meshes[0];
    assert_eq!(first.materials.len(), 2, "the sample has two materials");
    assert_eq!(first.materials[0].texture_changes.len(), 1);
    assert_eq!(first.materials[0].unknown_modifiers.len(), 1);
    assert_eq!(first.anims.len(), 1);
    assert_eq!(first.visibility.len(), 1);
    assert_eq!(first.bones.len(), 1);
}
