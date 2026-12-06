//! Unit tests for `super` (`scenery.rs`).

use bevy::mesh::Mesh;
use opts_model::{
    MapSplineInstanceRecord, SplineGraphicalProfileRecord, SplineProfilePointRecord, SplineRecord,
};

use super::*;

#[test]
fn test_extrude_spline_profile() {
    let mut profile = SplineRecord::default();
    profile
        .graphical_profiles
        .push(SplineGraphicalProfileRecord {
            texture_index: 0,
            points: vec![
                SplineProfilePointRecord {
                    x: -2.0,
                    z: 0.0,
                    u: 0.0,
                    v_slope: 0.2,
                },
                SplineProfilePointRecord {
                    x: 2.0,
                    z: 0.0,
                    u: 1.0,
                    v_slope: 0.2,
                },
            ],
        });

    let meshes = extrude_spline_profile(&profile, 10.0);
    assert_eq!(meshes.len(), 1);
    let (tex_idx, mesh) = &meshes[0];
    assert_eq!(*tex_idx, 0);

    // 2 points extruded produces 4 vertices and 2 triangles (6 indices)
    let positions = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
    assert_eq!(positions.len(), 4);
    assert_eq!(mesh.indices().unwrap().len(), 6);
}

fn flat_profile() -> SplineRecord {
    let mut p = SplineRecord::default();
    p.graphical_profiles.push(SplineGraphicalProfileRecord {
        texture_index: 0,
        points: vec![
            SplineProfilePointRecord {
                x: -2.0,
                z: 0.0,
                u: 0.0,
                v_slope: 0.2,
            },
            SplineProfilePointRecord {
                x: 2.0,
                z: 0.0,
                u: 1.0,
                v_slope: 0.2,
            },
        ],
    });
    p
}

fn inst(heading: f32, radius: f32) -> MapSplineInstanceRecord {
    MapSplineInstanceRecord {
        flag: 0,
        sli_file: String::new(),
        id_code: 1,
        conn_id_1: 0,
        conn_id_2: 0,
        position: [10.0, 20.0, 5.0],
        heading_deg: heading,
        length_m: 40.0,
        radius_m: radius,
        gradient_start: 0.0,
        gradient_end: 0.0,
        has_height_profile: false,
        mirrored: false,
        raw_params: Vec::new(),
    }
}

#[test]
fn straight_spline_heads_north_and_faces_up() {
    let meshes = extrude_spline_segment(&flat_profile(), &inst(0.0, 0.0), (300.0, 600.0));
    let mesh = &meshes[0].1;
    let pos: Vec<[f32; 3]> = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap()
        .to_vec();
    // Start: east 310, up 5, north 620 → Bevy (310 ± 2, 5, -620).
    assert!((pos[0][0] - 308.0).abs() < 1e-3 && (pos[1][0] - 312.0).abs() < 1e-3);
    assert!((pos[0][1] - 5.0).abs() < 1e-3);
    assert!((pos[0][2] + 620.0).abs() < 1e-3);
    // End is 40 m further north (more negative Bevy z).
    assert!((pos.last().unwrap()[2] + 660.0).abs() < 1e-3);
    let normals = mesh
        .attribute(Mesh::ATTRIBUTE_NORMAL)
        .unwrap()
        .as_float3()
        .unwrap();
    assert!(normals.iter().all(|n| n[1] > 0.99));
}

#[test]
fn heading_90_heads_east() {
    let meshes = extrude_spline_segment(&flat_profile(), &inst(90.0, 0.0), (0.0, 0.0));
    let pos = meshes[0]
        .1
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap();
    let last = pos.last().unwrap();
    assert!(
        last[0] > 10.0 + 39.0,
        "heading 90° must run towards +east, got {last:?}"
    );
}

#[test]
fn positive_radius_turns_right() {
    let meshes = extrude_spline_segment(&flat_profile(), &inst(0.0, 50.0), (0.0, 0.0));
    let pos = meshes[0]
        .1
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap();
    let end_mid = (pos[pos.len() - 1][0] + pos[pos.len() - 2][0]) / 2.0;
    assert!(
        end_mid > 10.0,
        "positive radius curves towards east (right) when heading north"
    );
}

mod mirror_tests;
