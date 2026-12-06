//! Helpers of the terrain tests: a flat tile, a spline profile, a straight spline and a height
//! sample.
#![allow(dead_code)] // Each test binary uses a subset of these helpers.

use opts_model::{MapSplineInstanceRecord, MapTerrainRecord, SplineRecord};
use opts_terrain_core::TileTerrain;

pub fn flat(h: f32) -> TileTerrain {
    TileTerrain::new(
        MapTerrainRecord {
            grid_cells: 60,
            heights: vec![h; 61 * 61],
        },
        5.0,
    )
}

/// A spline profile with one graphical ribbon per `parts` entry, built from `.sli` text so the
/// ground surface is the importer's (the same record the game gets).
pub fn profile(parts: &[&[(f32, f32)]]) -> SplineRecord {
    let mut text = String::new();
    for pts in parts {
        text.push_str("[profile]\n0\n");
        for &(x, z) in pts.iter() {
            text.push_str(&format!("[profilepnt]\n{x}\n{z}\n0\n0\n"));
        }
    }
    opts_importer::spline::spline_from_bytes(text.as_bytes()).expect("profile")
}

/// A straight spline heading north from `(x, y)` at height `z`.
pub fn spline(x: f32, y: f32, z: f32, length: f32) -> MapSplineInstanceRecord {
    MapSplineInstanceRecord {
        flag: 0,
        sli_file: String::new(),
        id_code: 1,
        conn_id_1: 0,
        conn_id_2: 0,
        position: [x, y, z],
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

pub fn h(t: &TileTerrain, i: usize, j: usize) -> f32 {
    t.grid.heights[j * 61 + i]
}
