//! Tests of the material records: each copied field against the parser, and material equality.

use super::*;
use opts_omsi::formats::scenery::SceneryObject;

#[test]
fn the_material_and_car_park_fields_are_copied_from_the_parser() {
    let text = "[mesh]\nbank.o3d\n[matl]\nwood.bmp\n3\n[matl_alpha]\n2\n[matl_lightmap]\nlm.bmp\nlamp_var\n\
        [matl_transmap]\n[usetexttexture]\n4\n[model]\nmodels/bus.cfg\n[carpark_p]\n";
    let sco = SceneryObject::parse(text.as_bytes()).unwrap();
    let r = scenery_from_bytes(text.as_bytes()).unwrap();
    let (got, want) = (&r.meshes[0].materials[0], &sco.meshes[0].materials[0]);
    assert_eq!(got.material_index, want.material_index);
    assert_eq!(got.alpha_mode, want.alpha_mode);
    assert_eq!(got.light_map_variable, want.light_map_variable);
    assert_eq!(got.trans_map, want.trans_map);
    assert_eq!(got.text_texture, want.text_texture);
    assert_eq!(got.alpha_mode, Some(2));
    assert_eq!(got.light_map_variable.as_deref(), Some("lamp_var"));
    assert!(got.trans_map);
    assert_eq!(got.text_texture, Some(4));
    assert_eq!(r.model_cfg, sco.model_cfg);
    assert_eq!(r.model_cfg.as_deref(), Some("models/bus.cfg"));
    assert_eq!(r.carpark_p, sco.carpark_p);
    assert!(r.carpark_p);
}

#[test]
fn the_remaining_material_fields_are_copied_from_the_parser() {
    let text = "[mesh]\nbank.o3d\n[matl]\nwood.bmp\n0\n[matl_envmap]\nenv.bmp\n0.5\n\
        [matl_envmap_mask]\n[matl_nozwrite]\n[matl_nozcheck]\n[matl_freetex]\nfree.bmp\n\
        [matl_change]\nchg.bmp\n2\nvar_x\n[alphascale]\nscale_var\n";
    let sco = SceneryObject::parse(text.as_bytes()).unwrap();
    let r = scenery_from_bytes(text.as_bytes()).unwrap();
    let (got, want) = (&r.meshes[0].materials[0], &sco.meshes[0].materials[0]);
    assert_eq!(got.env_map_factor, want.env_map.as_ref().map(|(_, f)| *f));
    assert_eq!(got.env_map_mask, want.env_map_mask);
    assert_eq!(got.no_z_write, want.no_z_write);
    assert_eq!(got.no_z_check, want.no_z_check);
    assert_eq!(got.free_tex, want.free_tex);
    assert_eq!(got.matl_change, want.matl_change);
    assert_eq!(got.alpha_scale, want.alpha_scale);
    assert_eq!(got.env_map_factor, Some(0.5));
    assert!(got.env_map_mask && got.no_z_write && got.no_z_check);
    assert_eq!(got.free_tex.as_deref(), Some("free.bmp"));
    assert_eq!(got.alpha_scale.as_deref(), Some("scale_var"));
}

#[test]
fn materials_are_equal_in_the_record_exactly_when_they_are_equal_in_the_parser() {
    // Each variant differs from the base in one field of the parser's material. The record
    // must equal the parser's material partition: the scan example keys on the record's Debug.
    let base = "[mesh]\nbank.o3d\n[matl]\nwood.bmp\n0\n";
    let extras = [
        "",
        "[matl_envmap]\nenv.bmp\n0.5\n",
        "[matl_envmap]\nenv.bmp\n0.7\n",
        "[matl_envmap_mask]\n",
        "[matl_nozwrite]\n",
        "[matl_nozcheck]\n",
        "[matl_freetex]\nfree.bmp\n",
        "[matl_change]\nchg.bmp\n2\nvar_x\n",
        "[alphascale]\nscale_var\n",
        "[matl_alpha]\n2\n",
    ];
    let parsed: Vec<_> = extras
        .iter()
        .map(|e| SceneryObject::parse(format!("{base}{e}").as_bytes()).unwrap())
        .collect();
    let recs: Vec<_> = extras
        .iter()
        .map(|e| scenery_from_bytes(format!("{base}{e}").as_bytes()).unwrap())
        .collect();
    for a in 0..extras.len() {
        for b in 0..extras.len() {
            let want = parsed[a].meshes[0].materials[0] == parsed[b].meshes[0].materials[0];
            let got = recs[a].meshes[0].materials[0] == recs[b].meshes[0].materials[0];
            assert_eq!(got, want, "variants {a} and {b}");
        }
    }
}
