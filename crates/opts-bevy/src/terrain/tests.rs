//! Unit tests of the terrain mesh and of the terrain cut mesh (the pure carve is in
//! `opts-terrain-core`).

use super::*;
use bevy::math::Vec3;
use opts_core::formats::map::{MapSplineInstance, MapTerrain};

mod mesh;

pub(super) fn flat(h: f32) -> TileTerrain {
    TileTerrain::new(
        MapTerrain {
            grid_cells: 60,
            heights: vec![h; 61 * 61],
        },
        5.0,
    )
}

/// A straight spline heading north from `(x, y)` at height `z`.
pub(super) fn spline(x: f32, y: f32, z: f32, length: f32) -> MapSplineInstance {
    MapSplineInstance {
        flag: 0,
        sli_file: String::new(),
        id_code: 1,
        conn_id_1: 0,
        conn_id_2: 0,
        position: Vec3::new(x, y, z),
        heading_deg: 0.0,
        length_m: length,
        radius_m: 0.0,
        gradient_start: 0.0,
        gradient_end: 0.0,
        has_height_profile: false,
        mirrored: false,
        raw_params: Vec::new(),
    }
}
