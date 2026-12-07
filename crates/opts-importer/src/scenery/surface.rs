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
mod tests {
    use super::test_record as record;
    use super::*;
    use opts_omsi::formats::scenery::SceneryObject;

    #[test]
    fn an_empty_base_yields_an_empty_record() {
        let r = base_surface_from_parsed(&BaseSurface::from_meshes(&[]));
        assert!(r.is_empty());
    }

    #[test]
    fn triangles_equal_the_parser_triangles() {
        // The parser's `Vec3` is named through a parsed light position (the importer has no
        // `glam` dependency); the triangle is three multiples of that point.
        let sco = SceneryObject::parse(b"[light_enh]\n1\n2\n3\n255\n128\n0\n0.5\nlamp\n").unwrap();
        let p = sco.lights[0].position;
        let parsed = BaseSurface::from_triangles(vec![[p, p * 2.0, p * 3.0]]);
        let r = base_surface_from_parsed(&parsed);
        assert_eq!(
            r.triangles,
            vec![[p.to_array(), (p * 2.0).to_array(), (p * 3.0).to_array()]]
        );
        assert!(!r.is_empty());
    }

    #[test]
    fn records_give_the_parser_base_field_by_field() {
        let positions = [
            [-5.0, 0.0, -5.0],
            [5.0, 0.25, -5.0],
            [5.0, 0.0, 5.0],
            [-5.0, 1.0, 5.0],
        ];
        let rec = record(&positions, &[[0, 1, 2], [0, 2, 3], [9, 0, 1]]);
        let r = base_surface_from_records(std::slice::from_ref(&rec));
        let parsed = BaseSurface::from_meshes(&[parsed_from_record(&rec)]);
        assert_eq!(
            r.triangles.len(),
            2,
            "the out-of-range index drops its triangle"
        );
        assert_eq!(r, base_surface_from_parsed(&parsed));
        assert_eq!(parsed_base_surface(&r).triangles().len(), 2);
    }
}
