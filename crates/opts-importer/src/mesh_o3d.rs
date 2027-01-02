//! An `.o3d` mesh as the `opts-model` record (M-0177 S8b): copies the parser's buffers, materials
//! and chunks field by field, and the layout the parser decides (`O3d::vertex_layout`). No value
//! is changed; a keyed mesh is copied as the parser left it (the probe's `exact::decode` is not
//! part of the record).

use opts_model::{
    BoneInfluenceRecord, MeshVertexLayout, O3dChunkRecord, O3dMaterialRecord, O3dRecord,
    O3dVertexRecord,
};
use opts_omsi::formats::o3d::chunks::{decode_bone_weights, BoneInfluence, TAG_BONE_WEIGHTS};
use opts_omsi::formats::o3d::{self, Material, O3d, UnknownChunk, Vertex, VertexLayout};

use crate::ScanError;

/// Parses the bytes of an `.o3d` file and copies it into the record.
///
/// # Errors
/// The bytes are not a readable `.o3d` mesh.
pub fn mesh_from_o3d_bytes(bytes: &[u8]) -> Result<O3dRecord, ScanError> {
    let mesh = o3d::parse(bytes).map_err(|e| ScanError(e.to_string()))?;
    Ok(mesh_from_parsed_o3d(&mesh))
}

/// Copies a parsed `.o3d` mesh into the record, with the layout the parser decides for it.
#[must_use]
pub fn mesh_from_parsed_o3d(o: &O3d) -> O3dRecord {
    O3dRecord {
        version: o.version,
        header_flags: o.header_flags,
        vertices: o.vertices.iter().map(vertex_from).collect(),
        indices: o.indices.clone(),
        face_materials: o.face_materials.clone(),
        materials: o.materials.iter().map(material_from).collect(),
        transform: o.transform,
        encryption_key: o.encryption_key,
        exact_decoded: o.exact_decoded,
        unknown_chunks: o.unknown_chunks.iter().map(chunk_from).collect(),
        vertex_layout: layout_from(o.vertex_layout()),
    }
}

/// Copies one parsed vertex into the record.
#[must_use]
pub fn vertex_from(v: &Vertex) -> O3dVertexRecord {
    O3dVertexRecord {
        position: v.position.to_array(),
        normal: v.normal.to_array(),
        uv: v.uv.to_array(),
        color: v.color,
    }
}

/// Copies one parsed material into the record.
#[must_use]
pub fn material_from(m: &Material) -> O3dMaterialRecord {
    O3dMaterialRecord {
        diffuse: m.diffuse,
        specular: m.specular,
        emissive: m.emissive,
        power: m.power,
        textures: m.textures.clone(),
    }
}

/// Copies one unparsed chunk into the record.
#[must_use]
pub fn chunk_from(c: &UnknownChunk) -> O3dChunkRecord {
    O3dChunkRecord {
        tag: c.tag,
        data: c.data.clone(),
    }
}

/// Maps the parser's layout decision onto the record's variant of it, one to one.
#[must_use]
pub fn layout_from(l: VertexLayout) -> MeshVertexLayout {
    match l {
        VertexLayout::Standard => MeshVertexLayout::Standard,
        VertexLayout::RecomputedNormals => MeshVertexLayout::RecomputedNormals,
        VertexLayout::AxisCycled => MeshVertexLayout::AxisCycled,
        VertexLayout::Unreadable => MeshVertexLayout::Unreadable,
    }
}

mod parsed;
pub use parsed::{bend_record, decode_exact_record, parsed_from_record};

#[cfg(test)]
#[path = "mesh_o3d/tests/unit.rs"]
mod tests;

/// The bone weights of a record, decoded from its `0x54` chunk as the parser decodes them
/// (`O3d::bone_influences`: the first such chunk; `None` without one or when it is truncated).
#[must_use]
pub fn bone_influences_from(o: &O3dRecord) -> Option<Vec<BoneInfluenceRecord>> {
    let chunk = o
        .unknown_chunks
        .iter()
        .find(|c| c.tag == TAG_BONE_WEIGHTS)?;
    decode_bone_weights(&chunk.data).map(|bones| bones.iter().map(bone_from).collect())
}

/// Copies one decoded bone into the record.
#[must_use]
pub fn bone_from(b: &BoneInfluence) -> BoneInfluenceRecord {
    BoneInfluenceRecord {
        name: b.name.clone(),
        entries: b.entries.clone(),
    }
}
