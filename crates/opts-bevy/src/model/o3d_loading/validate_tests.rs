//! Regression tests of the plausible-extent limit in the O3D validation (OPTS-197, from M-0066).

use super::validate::decode_and_validate_o3d;
use super::*;
use crate::model::MAX_PLAUSIBLE_EXTENT_M;
use bevy::math::Vec3;
use opts_model::{MeshVertexLayout, O3dRecord, O3dVertexRecord};

/// A plain (unkeyed) mesh whose two end vertices are `length` metres apart along x.
fn mesh_of_length(length: f32) -> O3dRecord {
    let vertex = |x: f32| O3dVertexRecord {
        position: Vec3::new(x, 0.0, 0.0).to_array(),
        ..O3dVertexRecord::default()
    };
    O3dRecord {
        version: 1,
        vertices: vec![vertex(0.0), vertex(length), vertex(0.0)],
        indices: vec![[0, 1, 2]],
        face_materials: vec![0],
        vertex_layout: MeshVertexLayout::Standard,
        ..O3dRecord::default()
    }
}

/// Runs the validation on one mesh and returns its verdict with the cache it wrote to.
fn validate(length: f32) -> (bool, ContentCache) {
    let mut models = vec![mesh_of_length(length)];
    let mut sc = TraceScratch::new();
    let mut cache = ContentCache::default();
    let ok = decode_and_validate_o3d(
        &mut models,
        Path::new("Extent_test.o3d"),
        &mut sc,
        &mut cache,
    );
    (ok, cache)
}

#[test]
fn the_plausible_extent_limit_is_3000_metres() {
    assert_eq!(MAX_PLAUSIBLE_EXTENT_M, 3000.0);
}

#[test]
fn a_mesh_just_under_the_extent_limit_passes_validation() {
    let (ok, cache) = validate(MAX_PLAUSIBLE_EXTENT_M - 0.5);
    assert!(ok, "a 2999.5 m mesh must pass the 3000 m extent limit");
    assert!(
        !cache.protected.contains(Path::new("Extent_test.o3d")),
        "an accepted mesh is not marked protected"
    );
}

#[test]
fn a_mesh_just_over_the_extent_limit_is_rejected() {
    let (ok, cache) = validate(MAX_PLAUSIBLE_EXTENT_M + 0.5);
    assert!(
        !ok,
        "a 3000.5 m mesh must be rejected by the 3000 m extent limit"
    );
    assert!(
        cache.protected.contains(Path::new("Extent_test.o3d")),
        "a rejected mesh is recorded as protected"
    );
}
