//! The parser's model of a record and back: the exact decode and the crossing bend, run by the
//! parser on a copy of the record (M-0177 S9b). The values are the parser's; the copy is exact.

use glam::{Vec2, Vec3};
use opts_model::{BaseSurfaceRecord, O3dRecord};
use opts_omsi::formats::o3d::{self, Material, O3d, UnknownChunk, Vertex};

use super::mesh_from_parsed_o3d;
use crate::scenery::parsed_base_surface;

#[cfg(test)]
#[path = "parsed/tests/unit.rs"]
mod tests;

/// The parser's `.o3d` model of a record, every field copied (the layout is the parser's own
/// decision, recomputed from the copy and not stored in `O3d`). The inverse of
/// [`mesh_from_parsed_o3d`] on every field the record carries.
#[must_use]
pub fn parsed_from_record(r: &O3dRecord) -> O3d {
    O3d {
        version: r.version,
        header_flags: r.header_flags,
        vertices: r
            .vertices
            .iter()
            .map(|v| Vertex {
                position: Vec3::from_array(v.position),
                normal: Vec3::from_array(v.normal),
                uv: Vec2::from_array(v.uv),
                color: v.color,
            })
            .collect(),
        indices: r.indices.clone(),
        face_materials: r.face_materials.clone(),
        materials: r
            .materials
            .iter()
            .map(|m| Material {
                diffuse: m.diffuse,
                specular: m.specular,
                emissive: m.emissive,
                power: m.power,
                textures: m.textures.clone(),
            })
            .collect(),
        transform: r.transform,
        encryption_key: r.encryption_key,
        exact_decoded: r.exact_decoded,
        unknown_chunks: r
            .unknown_chunks
            .iter()
            .map(|c| UnknownChunk {
                tag: c.tag,
                data: c.data.clone(),
            })
            .collect(),
    }
}

/// Decodes a keyed record's positions exactly, as the parser's `o3d::exact::decode` does, and
/// copies the result back. Returns whether the parser decoded it; a record without a key is left
/// as it is.
pub fn decode_exact_record(o: &mut O3dRecord) -> bool {
    if o.encryption_key.is_none() {
        return false;
    }
    let mut parsed = parsed_from_record(o);
    let decoded = o3d::exact::decode(&mut parsed).is_some();
    *o = mesh_from_parsed_o3d(&parsed);
    decoded
}

/// Bends a record over a crossing base, as the parser's `BaseSurface::bend_mesh` bends its model:
/// the record is copied through the parser's model and back, and its layout is recomputed.
pub fn bend_record(base: &BaseSurfaceRecord, o: &mut O3dRecord) {
    let mut parsed = parsed_from_record(o);
    parsed_base_surface(base).bend_mesh(&mut parsed);
    *o = mesh_from_parsed_o3d(&parsed);
}
