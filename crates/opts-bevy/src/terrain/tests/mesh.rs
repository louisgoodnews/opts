//! The terrain mesh: its height follows the triangles, the frame of a shifted tile, and the vertices.

use super::*;
use bevy::math::Vec3;
use bevy::mesh::Mesh;

#[test]
fn terrain_height_follows_the_mesh_triangles() {
    let mut heights = vec![0.0; 61 * 61];
    for (k, v) in heights.iter_mut().enumerate() {
        *v = ((k * 7919) % 13) as f32;
    }
    let t = TileTerrain::new(
        MapTerrainRecord {
            grid_cells: 60,
            heights,
        },
        5.0,
    );
    let mesh = build_terrain_mesh(&t.grid, (0.0, 0.0), 5.0, false);
    let pos = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|a| a.as_float3())
        .expect("positions")
        .to_vec();
    let Some(bevy::mesh::Indices::U32(idx)) = mesh.indices() else {
        panic!("indices")
    };
    // Both triangles of cell (3, 4): sample their centroids and interpolate the mesh's own
    // triangle there.
    let cell = 4 * 60 + 3;
    for tri in [
        &idx[cell * 6..cell * 6 + 3],
        &idx[cell * 6 + 3..cell * 6 + 6],
    ] {
        let v: Vec<Vec3> = tri.iter().map(|&i| Vec3::from(pos[i as usize])).collect();
        for wts in [[1.0 / 3.0; 3], [0.6, 0.3, 0.1], [0.1, 0.1, 0.8]] {
            let p = v[0] * wts[0] + v[1] * wts[1] + v[2] * wts[2];
            let got = t.height(p.x, -p.z);
            assert!((got - p.y).abs() < 1e-4, "{got} vs mesh {}", p.y);
        }
    }
}

#[test]
fn terrain_mesh_has_one_vertex_per_grid_point() {
    let mesh = build_terrain_mesh(&flat(1.0).grid, (300.0, 0.0), 5.0, false);
    assert_eq!(mesh.count_vertices(), 61 * 61);
}
