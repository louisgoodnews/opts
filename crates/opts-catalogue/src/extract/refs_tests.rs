//! Pins the reference list `refs.rs` builds from the importer's native records: the order,
//! roles and candidate paths the catalogue stores for scenery objects and splines.

use opts_model::{MaterialRef, MeshRef, SceneryRecord, SplineRecord, SplineTextureRecord};

use super::refs::{scenery_refs, spline_refs};

fn names(refs: &[(&'static str, String, Vec<String>)]) -> Vec<(&'static str, String)> {
    refs.iter().map(|(r, n, _)| (*r, n.clone())).collect()
}

#[test]
fn a_scenery_record_yields_its_references_in_catalogue_order() {
    let rec = SceneryRecord {
        meshes: vec![MeshRef {
            file: "a.o3d".into(),
            materials: vec![MaterialRef {
                texture: "w.bmp".into(),
                light_map: Some("lm.bmp".into()),
                night_map: None,
                env_map_texture: Some("env.bmp".into()),
                ..Default::default()
            }],
            ..Default::default()
        }],
        collision_meshes: vec!["c.o3d".into()],
        spline_profiles: vec!["road.sli".into()],
        scripts: vec!["s.lua".into()],
        sound: Some("snd.wav".into()),
        tree_texture: Some("leaf.tga".into()),
        ..Default::default()
    };
    let refs = scenery_refs("Sceneryobjects/P", &rec);
    assert_eq!(
        names(&refs),
        vec![
            ("model", "a.o3d".to_string()),
            ("texture", "w.bmp".to_string()),
            ("texture", "lm.bmp".to_string()),
            ("texture", "env.bmp".to_string()),
            ("model", "c.o3d".to_string()),
            ("spline", "road.sli".to_string()),
            ("script", "s.lua".to_string()),
            ("sound", "snd.wav".to_string()),
            ("texture", "leaf.tga".to_string()),
        ]
    );
    assert_eq!(
        refs[0].2,
        vec![
            "Sceneryobjects/P/model/a.o3d".to_string(),
            "Sceneryobjects/P/a.o3d".to_string(),
        ]
    );
    assert_eq!(refs[1].2[0], "Sceneryobjects/P/texture/w.bmp");
    assert_eq!(refs[5].2, vec!["road.sli", "Sceneryobjects/P/road.sli"]);
    assert_eq!(refs[6].2, vec!["Sceneryobjects/P/s.lua"]);
}

#[test]
fn a_spline_record_yields_its_non_empty_textures() {
    let rec = SplineRecord {
        textures: vec![
            SplineTextureRecord::default(),
            SplineTextureRecord {
                file: "road.bmp".into(),
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    let refs = spline_refs("Splines/R", &rec);
    assert_eq!(names(&refs), vec![("texture", "road.bmp".to_string())]);
    assert_eq!(refs[0].2[0], "Splines/R/texture/road.bmp");
}
