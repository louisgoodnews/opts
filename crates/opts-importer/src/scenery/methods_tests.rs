//! The record methods agree with the parser's methods on the parsed object (M-0177 S9e3).

use super::methods::*;
use crate::scenery::scenery_from_object;
use opts_omsi::formats::scenery::{SceneryObject, ScoMesh, ScoPath};

fn path() -> ScoPath {
    ScoPath {
        start: glam::Vec3::ZERO,
        heading_deg: 0.0,
        radius_m: -1.0,
        length_m: 10.0,
        slope_start: 0.0,
        slope_end: 0.0,
        path_type: 0,
        width_m: 3.0,
        direction: 2,
        extra: None,
        traffic_light_index: None,
        approach_distance_m: None,
        switch_position: None,
    }
}

/// Each case: the parser object, and the file name the depot rule is asked about.
fn cases() -> Vec<(SceneryObject, &'static str)> {
    let mut editor_mesh = ScoMesh::new("a.o3d");
    editor_mesh.only_editor = true;
    let depot_with_path = SceneryObject {
        depot: true,
        groups: vec!["Parks".into()],
        paths: vec![path()],
        meshes: vec![ScoMesh::new("b.o3d")],
        ..SceneryObject::default()
    };
    let crossing = SceneryObject {
        groups: vec!["Kreuzungen".into()],
        ..depot_with_path.clone()
    };
    let hidden = SceneryObject {
        depot: true,
        meshes: vec![editor_mesh.clone(), ScoMesh::new("c.o3d")],
        ..SceneryObject::default()
    };
    vec![
        (depot_with_path, "Sceneryobjects/depot.sco"),
        (crossing, "Sceneryobjects/crossing.sco"),
        (hidden, "x.sco"),
        (SceneryObject::default(), "x.sco"),
        (
            SceneryObject {
                only_editor: true,
                meshes: vec![ScoMesh::new("d.o3d")],
                ..SceneryObject::default()
            },
            "x.sco",
        ),
    ]
}

#[test]
fn the_record_methods_agree_with_the_parser_on_every_case() {
    for (parsed, file) in cases() {
        let rec = scenery_from_object(&parsed);
        assert_eq!(
            is_depot_place(&rec, file),
            parsed.is_depot_place(file),
            "depot {file}"
        );
        assert_eq!(is_editor_only(&rec), parsed.is_editor_only(), "editor only");
        for i in 0..parsed.meshes.len() + 1 {
            assert_eq!(mesh_in_game(&rec, i), parsed.mesh_in_game(i), "mesh {i}");
        }
    }
}
