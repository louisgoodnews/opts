//! Quad and polygon face triangulation for DirectX `.x` meshes.
//!
//! OMSI in-engine mutation tests (T10) proved that 4-vertex quad faces
//! `4; i0, i1, i2, i3` are split into two CCW triangles:
//! - Triangle 1: `[i0, i1, i2]`
//! - Triangle 2: `[i0, i2, i3]`
//!
//! Both triangles share the face's material assignment from `MeshMaterialList`.

use crate::formats::x::error::XParseError;

/// Triangulates a single face polygon into a sequence of CCW triangle index tuples.
///
/// # Arguments
/// * `indices` - Vertex indices comprising the face polygon (length 3 or 4).
/// * `vertex_count` - Total number of available vertices (for bounds checking).
///
/// # Errors
/// * Returns [`XParseError::IndexOutOfBounds`] if any vertex index is `>= vertex_count`.
pub fn triangulate_face(
    indices: &[u32],
    vertex_count: usize,
) -> Result<Vec<[u32; 3]>, XParseError> {
    for &idx in indices {
        if idx as usize >= vertex_count {
            return Err(XParseError::IndexOutOfBounds {
                index: idx,
                vertex_count,
            });
        }
    }

    match indices.len() {
        3 => Ok(vec![[indices[0], indices[1], indices[2]]]),
        4 => Ok(vec![
            [indices[0], indices[1], indices[2]],
            [indices[0], indices[2], indices[3]],
        ]),
        // N-gons (5+ vertices) are fan-triangulated from the first vertex, which generalises
        // the quad rule above. Degenerate faces with fewer than three vertices have no area.
        n if n >= 5 => Ok((1..n - 1)
            .map(|k| [indices[0], indices[k], indices[k + 1]])
            .collect()),
        _ => Ok(Vec::new()),
    }
}

/// Converts a set of raw face polygons into triangulated indices and per-triangle material slots.
///
/// When a quad face is split into two triangles, both resulting triangles inherit
/// the original face's material index.
///
/// # Arguments
/// * `raw_faces` - Polygons with variable vertex count (3 or 4).
/// * `face_materials` - Optional per-face material slot indices.
/// * `vertex_count` - Total vertex count for bounds validation.
pub fn triangulate_faces_with_materials(
    raw_faces: &[Vec<u32>],
    face_materials: Option<&[u32]>,
    vertex_count: usize,
) -> Result<(Vec<[u32; 3]>, Vec<u32>), XParseError> {
    let mut triangles = Vec::new();
    let mut materials = Vec::new();

    for (face_idx, face) in raw_faces.iter().enumerate() {
        let tri_list = triangulate_face(face, vertex_count)?;
        let mat_id = face_materials
            .and_then(|m| m.get(face_idx).copied())
            .unwrap_or(0);

        for tri in tri_list {
            triangles.push(tri);
            materials.push(mat_id);
        }
    }

    Ok((triangles, materials))
}

#[cfg(test)]
#[path = "triangulate/tests/unit.rs"]
mod tests;
