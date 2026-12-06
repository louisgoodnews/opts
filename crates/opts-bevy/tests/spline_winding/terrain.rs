//! Terrain under a road is carved, and only ground surfaces count.

use super::*;
use opts_model::MapTerrainRecord;

/// The record of a profile with the given points (x, z), read through the importer from `.sli`
/// text, because the ground surface the carve reads is computed there. `height` adds the usual
/// height profile (x -4..4 at 0.1 m).
fn surfaced(points: &[(f32, f32)], height: bool) -> SplineRecord {
    let mut text = String::from("[profile]\n0\n");
    for (x, z) in points {
        text.push_str(&format!("[profilepnt]\n{x}\n{z}\n0\n1\n"));
    }
    if height {
        text.push_str("[heightprofile]\n-4\n4\n0.1\n0.1\n");
    }
    opts_importer::spline::spline_from_bytes(text.as_bytes()).expect("test profile")
}

fn carve(heights: f32, prof: &SplineRecord, inst: &MapSplineInstanceRecord) -> MapTerrainRecord {
    let terrain = TileTerrain::new(
        MapTerrainRecord {
            grid_cells: 60,
            heights: vec![heights; 61 * 61],
        },
        TERRAIN_CELL_M,
    );
    carve_terrain(&terrain, &spline_ground_triangles(prof, inst, (0.0, 0.0)))
        .0
        .grid
}

#[test]
fn terrain_never_covers_a_road() {
    // Flat terrain 0.25 m above the road datum (the Waldhofen curb-strip situation).
    let dim = 61;
    let inst = instance(0.0, 0.0, 0.0, false);
    let prof = surfaced(&[(-4.0, 0.1), (4.0, 0.1)], true);
    let carved = carve(10.25, &prof, &inst);
    // Road runs north from (50, 50) for 40 m, 8 m wide, surface at 10.1.
    for j in 0..dim {
        for i in 0..dim {
            let (x, y) = (i as f32 * TERRAIN_CELL_M, j as f32 * TERRAIN_CELL_M);
            let h = carved.heights[j * dim + i];
            if (46.0..=54.0).contains(&x) && (50.0..=90.0).contains(&y) {
                assert!(h < 10.1, "terrain {h} covers the road at ({x}, {y})");
            }
            if !(40.0..=60.0).contains(&x) {
                assert_eq!(h, 10.25, "terrain away from the road must stay as authored");
            }
        }
    }
}

#[test]
fn splines_without_ground_surface_leave_terrain_alone() {
    // A wall: vertical faces and a top 2 m up are no ground surface.
    let prof = surfaced(&[(-0.2, 0.0), (-0.2, 2.0), (0.2, 2.0), (0.2, 0.0)], true);
    let carved = carve(10.5, &prof, &instance(0.0, 0.0, 0.0, false));
    assert!(carved.heights.iter().all(|h| *h == 10.5));
}

#[test]
fn flat_ground_surfaces_are_not_covered_but_cuttings_stay() {
    // An 8 m pavement without height profile, terrain 8 cm above it: lowered onto it.
    let prof = surfaced(&[(-4.0, 0.0), (4.0, 0.0)], false);
    let carved = carve(10.08, &prof, &instance(0.0, 0.0, 0.0, false));
    assert!(carved.heights.iter().any(|h| *h < 10.0));
    // Terrain 2 m above it (a hill over a tunnel) stays as authored.
    let carved = carve(12.0, &prof, &instance(0.0, 0.0, 0.0, false));
    assert!(carved.heights.iter().all(|h| *h == 12.0));
}
