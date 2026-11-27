//! Tests of the terrain shaped to aligned splines: the mesh (the height tests are in
//! `opts-terrain-core`).

use super::super::tests::{flat, spline};
use super::*;
use crate::terrain::TileTerrain;
use opts_core::formats::scenery::SplineProfile;

/// A road 12 m down in a trough: the half profile of `RQ_28_Half.sli` (0 … 12.5 m at +0.1).
fn half_road() -> SplineProfile {
    SplineProfile::parse(b"[heightprofile]\r\n0\r\n12.5\r\n0.1\r\n0.1\r\n").expect("profile")
}

fn trough() -> (TileTerrain, TerrainCut) {
    let ground = flat(0.0);
    // Heading north from (150, 50) for 100 m at -12 m, the strip to the east of the axis.
    let tris = spline_cut_triangles(&half_road(), &spline(150.0, 50.0, -12.0, 100.0), (0.0, 0.0));
    (ground, TerrainCut::new(tris, Vec::new(), 5.0))
}

#[test]
fn the_mesh_follows_the_strip_and_steps_down_at_its_edges() {
    let (ground, cut) = trough();
    let mesh = build_cut_terrain_mesh(&ground.grid, (0.0, 0.0), 5.0, false, &cut);
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("positions");
    };
    // Only the vertices a triangle uses (the grid keeps its unused points).
    let used: std::collections::HashSet<u32> = mesh
        .indices()
        .expect("indices")
        .iter()
        .map(|i| i as u32)
        .collect();
    let pos: Vec<[f32; 3]> = used.iter().map(|&i| pos[i as usize]).collect();
    // Bevy: (east, height, -north).
    let deep = pos.iter().filter(|p| p[1] < -11.0).count();
    assert!(deep > 0, "vertices at the road's height");
    let covering = pos
        .iter()
        .filter(|p| p[1] > -1.0 && p[0] > 150.5 && p[0] < 162.0 && -p[2] > 51.0 && -p[2] < 149.0)
        .count();
    let bad: Vec<_> = pos
        .iter()
        .filter(|p| p[1] > -1.0 && p[0] > 150.5 && p[0] < 162.0 && -p[2] > 51.0 && -p[2] < 149.0)
        .collect();
    assert_eq!(covering, 0, "no terrain vertex over the trough: {bad:?}");
    // A step along each long edge: faces from -11.93 m up to the ground at 0.
    let step_tops = pos
        .iter()
        .filter(|p| (p[0] - 162.5).abs() < 1e-3 && p[1] > -0.01)
        .count();
    assert!(
        step_tops > 0,
        "a step joins the strip to the ground at its east edge"
    );
}
