//! Parsing a mesh file (`.o3d` or DirectX `.x`) into `.o3d` records (M-0177 S9a), and into the
//! parser's `.o3d` models for the callers not yet moved.

use std::path::Path;

use bevy::math::{Vec2, Vec3};
use opts_core::formats::o3d::{Material, O3d, UnknownChunk, Vertex};
use opts_importer::mesh_o3d::{layout_from, mesh_from_o3d_bytes};
use opts_importer::mesh_x::mesh_from_x_bytes;
use opts_model::{
    MeshVertexLayout, O3dMaterialRecord, O3dRecord, O3dVertexRecord, XMaterialRecord,
    XSubMeshRecord,
};

use super::frames::collect_frame_submeshes;

/// Parses an `.o3d` or DirectX `.x` mesh file into one or more `.o3d` records.
///
/// `.x` sub-meshes are normalised into the `.o3d` representation so both formats share the same
/// handedness conversion and material handling.
///
/// # Errors
/// The bytes are not a readable mesh of the file's format.
pub fn parse_mesh_records(path: &Path, bytes: &[u8]) -> Result<Vec<O3dRecord>, String> {
    if !is_x(path) {
        return mesh_from_o3d_bytes(bytes).map(|m| vec![m]).map_err(|e| e.0);
    }
    let x = mesh_from_x_bytes(bytes).map_err(|e| e.0)?;
    let mut subs: Vec<(&XSubMeshRecord, Option<[[f32; 4]; 4]>)> =
        x.top_level_meshes.iter().map(|m| (m, None)).collect();
    for frame in &x.frames {
        collect_frame_submeshes(frame, None, &mut subs);
    }
    // One file-wide material palette: the sub-meshes' material lists are concatenated in file
    // order (as a loader that collapses the frame hierarchy into one mesh does) and each
    // sub-mesh's slots are offset into it, so `[matl]` entries (which name a native texture and
    // its occurrence) see the materials of the whole file, as for an `.o3d`. With per-sub-mesh
    // palettes an override for the text quad of a two-frame street sign also matched the plate's
    // slot 0 through the slot-index fallback of `find_override` (Berlin-Spandau report, System
    // 2 item 3). Equal materials of different sub-meshes stay separate slots:
    // `Ruede/Tree_Street_01.sco` gives `[matl_alpha] 1` to occurrence 1 of `Tree_Street_01.tga`,
    // which is the material of the file's third frame (`Plane`), not of the second (`Tube`).
    let mut palette: Vec<&XMaterialRecord> = Vec::new();
    let mut remaps: Vec<Vec<u16>> = Vec::with_capacity(subs.len());
    for (sub, _) in &subs {
        let local = if sub.materials.is_empty() {
            &x.global_materials
        } else {
            &sub.materials
        };
        let offset = palette.len();
        palette.extend(local.iter());
        remaps.push(
            (0..local.len())
                .map(|i| u16::try_from(offset + i).unwrap_or(u16::MAX))
                .collect(),
        );
    }
    let materials: Vec<O3dMaterialRecord> = palette
        .iter()
        .map(|m| O3dMaterialRecord {
            diffuse: m.diffuse,
            specular: m.specular,
            emissive: m.emissive,
            power: m.power,
            textures: m.texture_filename.clone().into_iter().collect(),
        })
        .collect();
    Ok(subs
        .into_iter()
        .zip(remaps)
        .map(|((sub, transform), remap)| {
            let mut record = O3dRecord {
                vertices: sub
                    .vertices
                    .iter()
                    .map(|v| O3dVertexRecord {
                        position: v.position,
                        normal: v.normal,
                        uv: v.uv,
                        color: None,
                    })
                    .collect(),
                indices: sub.indices.clone(),
                // A slot outside the sub-mesh's own list stays out of the palette (as before).
                face_materials: sub
                    .face_materials
                    .iter()
                    .map(|&m| {
                        remap.get(m as usize).copied().unwrap_or_else(|| {
                            u16::try_from(materials.len() + m as usize).unwrap_or(u16::MAX)
                        })
                    })
                    .collect(),
                materials: materials.clone(),
                transform,
                ..O3dRecord::default()
            };
            record.vertex_layout = layout_of(&record);
            record
        })
        .collect())
}

/// Parses an `.o3d` or DirectX `.x` mesh file into the parser's `.o3d` models. A boundary shim
/// for the loaders and tools not yet moved to [`parse_mesh_records`]: the records are copied back.
///
/// # Errors
/// The bytes are not a readable mesh of the file's format.
pub fn parse_mesh_file(path: &Path, bytes: &[u8]) -> Result<Vec<O3d>, String> {
    parse_mesh_records(path, bytes).map(|records| records.iter().map(o3d_from_record).collect())
}

fn is_x(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case("x"))
}

/// The layout the parser decides for a record: the parser's `O3d::vertex_layout` of the copy.
fn layout_of(record: &O3dRecord) -> MeshVertexLayout {
    layout_from(o3d_from_record(record).vertex_layout())
}

/// The parser's `.o3d` model of a record, every field copied (the layout is the parser's own
/// decision and is not stored in `O3d`).
#[must_use]
pub(crate) fn o3d_from_record(r: &O3dRecord) -> O3d {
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
