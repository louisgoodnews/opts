//! The base surface of a `[crossing_heightdeformation]` object: the parser's `BaseSurface`, copied
//! as plain triangles. The caller reads the base mesh; the record never does (R1). The parser's
//! algorithms run here, on copies, so no value is re-derived (R3).

use glam::Vec3;
use opts_model::{BaseSurfaceRecord, O3dRecord};
use opts_omsi::formats::scenery::BaseSurface;

use crate::mesh_o3d::parsed_from_record;

/// The triangles of a parsed base surface, as the native record (in mesh axes, in mesh order).
#[must_use]
pub fn base_surface_from_parsed(s: &BaseSurface) -> BaseSurfaceRecord {
    BaseSurfaceRecord {
        triangles: s
            .triangles()
            .iter()
            .map(|t| t.map(|v| v.to_array()))
            .collect(),
    }
}

/// The parser's base surface of a record: the same triangles, every value copied exactly. Used
/// to run the parser's own bend, ground-face and bent-object algorithms.
#[must_use]
pub(crate) fn parsed_base_surface(base: &BaseSurfaceRecord) -> BaseSurface {
    BaseSurface::from_triangles(
        base.triangles
            .iter()
            .map(|t| t.map(Vec3::from_array))
            .collect(),
    )
}

/// The base surface of a crossing base mesh, from its decoded `.o3d` records (the parser's
/// `BaseSurface::from_meshes` over the same meshes).
#[must_use]
pub fn base_surface_from_records(meshes: &[O3dRecord]) -> BaseSurfaceRecord {
    let parsed: Vec<_> = meshes.iter().map(parsed_from_record).collect();
    base_surface_from_parsed(&BaseSurface::from_meshes(&parsed))
}

/// A record with the given positions and triangles (no materials, no chunks), for tests.
#[cfg(test)]
pub(crate) fn test_record(positions: &[[f32; 3]], indices: &[[u32; 3]]) -> O3dRecord {
    use opts_model::{MeshVertexLayout, O3dVertexRecord};
    O3dRecord {
        version: 0,
        header_flags: 0,
        vertices: positions
            .iter()
            .map(|&position| O3dVertexRecord {
                position,
                normal: [0.0, 1.0, 0.0],
                uv: [0.0, 0.0],
                color: None,
            })
            .collect(),
        indices: indices.to_vec(),
        face_materials: Vec::new(),
        materials: Vec::new(),
        transform: None,
        encryption_key: None,
        exact_decoded: false,
        unknown_chunks: Vec::new(),
        vertex_layout: MeshVertexLayout::Standard,
    }
}

#[cfg(test)]
#[path = "surface/tests/unit.rs"]
mod tests;
