//! Tests of the scenery scan: the parser values copied into the records.

use super::*;
use opts_omsi::formats::scenery::SceneryObject;

const SCO: &str = "[friendlyname]\nBank\n[groups]\n1\nParks\n[mesh]\nbank.o3d\n[matl]\nwood.bmp\n0\n[matl_lightmap]\nlm.bmp\n[matl_nightmap]\nnm.bmp\n[matl_envmap]\nenv.bmp\n0.5\n[collision_mesh]\ncoll.o3d\n[tree]\nleaf.tga\n20\n30\n0.7\n1.0\n";

#[test]
fn a_scenery_object_yields_its_name_meshes_and_material_textures() {
    let r = scenery_from_bytes(SCO.as_bytes()).unwrap();
    assert_eq!(r.friendly_name.as_deref(), Some("Bank"));
    assert_eq!(r.meshes.len(), 1);
    assert_eq!(r.meshes[0].file, "bank.o3d");
    assert_eq!(
        r.meshes[0].materials,
        vec![MaterialRef {
            texture: "wood.bmp".into(),
            light_map: Some("lm.bmp".into()),
            night_map: Some("nm.bmp".into()),
            env_map_texture: Some("env.bmp".into()),
            ..Default::default()
        }]
    );
    assert_eq!(r.collision_meshes, vec!["coll.o3d"]);
    assert_eq!(r.tree_texture.as_deref(), Some("leaf.tga"));
}

#[test]
fn lights_surface_flag_and_crossing_base_come_from_the_parser() {
    let r = scenery_from_bytes(
        b"[surface]\n[light_enh]\n1\n2\n3\n255\n128\n0\n0.5\nlamp\n[crossing_heightdeformation]\nbase.o3d\n",
    )
    .unwrap();
    assert!(r.surface);
    assert_eq!(r.crossing_deformation.as_deref(), Some("base.o3d"));
    assert_eq!(r.lights.len(), 1);
    assert_eq!(r.lights[0].variable, "lamp");
}

#[test]
fn the_mesh_and_object_flags_are_copied_from_the_parser() {
    let text = "[nomaplighting]\n[lod]\n2.5\n[mesh]\nbody.o3d\n[visible]\nred\n1\n\
        [newanim]\norigin_rot_x\n10\nanim_rot\nrot_var\n0.5\ndelay\n0.1\n\
        [mesh]\nhelper.o3d\n[onlyeditor]\n";
    let sco = SceneryObject::parse(text.as_bytes()).unwrap();
    let r = scenery_from_bytes(text.as_bytes()).unwrap();
    assert_eq!(r.no_map_lighting, sco.no_map_lighting);
    assert!(r.no_map_lighting);
    assert_eq!(r.meshes.len(), sco.meshes.len());
    for (got, want) in r.meshes.iter().zip(&sco.meshes) {
        assert_eq!(got.lod_threshold, want.lod_threshold);
        assert_eq!(got.only_editor, want.only_editor);
        assert_eq!(got.animations.len(), want.animations.len());
        assert_eq!(
            got.visible
                .as_ref()
                .map(|v| (v.variable.as_str(), v.expected_value)),
            want.visible.as_ref().map(|(v, x)| (v.as_str(), *x)),
        );
    }
    assert_eq!(r.meshes[0].lod_threshold, Some(2.5));
    let vis = r.meshes[0].visible.as_ref().expect("visible");
    assert_eq!((vis.variable.as_str(), vis.expected_value), ("red", 1.0));
    assert_eq!(
        r.meshes[0].animations[0].delay,
        sco.meshes[0].animations[0].delay
    );
    assert!(r.meshes[0].animations[0].anim_rot.is_some());
    assert!(!r.meshes[0].only_editor);
    assert!(r.meshes[1].only_editor);
    assert_eq!(r.meshes[1].lod_threshold, Some(2.5));
}

#[test]
fn map_lights_and_mouse_events_are_copied_from_the_parser() {
    let text = "[maplight]\n1\n2\n3\n0.5\n0.25\n0.75\n4\n[mesh]\nbtn.o3d\n[mouseevent]\nclick_me\n";
    let sco = SceneryObject::parse(text.as_bytes()).unwrap();
    let r = scenery_from_bytes(text.as_bytes()).unwrap();
    assert_eq!(r.map_lights.len(), sco.map_lights.len());
    let (got, want) = (&r.map_lights[0], &sco.map_lights[0]);
    assert_eq!(got.position, want.position.to_array());
    assert_eq!(got.color, want.color.to_array());
    assert_eq!(got.radius, want.radius);
    assert_eq!(r.meshes[0].mouse_event, sco.meshes[0].mouse_event);
    assert_eq!(r.meshes[0].mouse_event.as_deref(), Some("click_me"));
}

#[test]
fn an_object_without_a_name_has_no_friendly_name() {
    let r = scenery_from_bytes(b"[mesh]\na.o3d\n").unwrap();
    assert_eq!(r.friendly_name, None);
    assert_eq!(r.meshes[0].materials, Vec::new());
}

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
