//! A DirectX `.x` mesh as the `opts-model` record (M-0177 S8a): copies the parser's frames,
//! sub-meshes and materials field by field. The frame hierarchy is kept as the file gives it.

use opts_model::{XFrameRecord, XMaterialRecord, XMeshRecord, XSubMeshRecord, XVertexRecord};
use opts_omsi::formats::x::{self, XFrame, XMaterial, XMesh, XSubMesh, XVertex};

use crate::ScanError;

/// Parses the bytes of a `.x` file and copies it into the record.
///
/// # Errors
/// The bytes are not a readable `.x` mesh.
pub fn mesh_from_x_bytes(bytes: &[u8]) -> Result<XMeshRecord, ScanError> {
    let mesh = x::parse_x(bytes).map_err(|e| ScanError(e.to_string()))?;
    Ok(mesh_from_parsed_x(&mesh))
}

/// Copies a parsed `.x` mesh into the record.
#[must_use]
pub fn mesh_from_parsed_x(x: &XMesh) -> XMeshRecord {
    XMeshRecord {
        frames: x.frames.iter().map(frame_from).collect(),
        top_level_meshes: x.top_level_meshes.iter().map(sub_mesh_from).collect(),
        global_materials: x.global_materials.iter().map(material_from).collect(),
    }
}

/// Copies one parsed frame, its meshes and its children (recursively).
#[must_use]
pub fn frame_from(f: &XFrame) -> XFrameRecord {
    XFrameRecord {
        name: f.name.clone(),
        transform: f.transform,
        meshes: f.meshes.iter().map(sub_mesh_from).collect(),
        children: f.children.iter().map(frame_from).collect(),
    }
}

/// Copies one parsed sub-mesh into the record.
#[must_use]
pub fn sub_mesh_from(m: &XSubMesh) -> XSubMeshRecord {
    XSubMeshRecord {
        name: m.name.clone(),
        vertices: m.vertices.iter().map(vertex_from).collect(),
        indices: m.indices.clone(),
        face_materials: m.face_materials.clone(),
        materials: m.materials.iter().map(material_from).collect(),
    }
}

/// Copies one parsed vertex into the record.
#[must_use]
pub fn vertex_from(v: &XVertex) -> XVertexRecord {
    XVertexRecord {
        position: v.position.to_array(),
        normal: v.normal.to_array(),
        uv: v.uv.to_array(),
    }
}

/// Copies one parsed material into the record.
#[must_use]
pub fn material_from(m: &XMaterial) -> XMaterialRecord {
    XMaterialRecord {
        name: m.name.clone(),
        diffuse: m.diffuse,
        power: m.power,
        specular: m.specular,
        emissive: m.emissive,
        texture_filename: m.texture_filename.clone(),
    }
}

#[cfg(test)]
#[path = "mesh_x/tests/unit.rs"]
mod tests;
