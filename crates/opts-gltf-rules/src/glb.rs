//! Reads the measurements of a `.glb` from its JSON chunk. The binary chunk is not read.

use serde_json::Value;
use thiserror::Error;

use crate::summary::MeshSummary;

const MAGIC: &[u8] = b"glTF";
const JSON_CHUNK: u32 = 0x4E4F_534A;

/// Why a `.glb` could not be read.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum GlbError {
    /// The bytes do not start with the glTF 2 header.
    #[error("not a glTF 2 binary: magic or version is wrong")]
    NotGlb,
    /// The first chunk is not a complete JSON chunk.
    #[error("glb JSON chunk is missing or truncated")]
    MissingJson,
    /// The JSON chunk does not parse.
    #[error("glb JSON does not parse: {0}")]
    Json(String),
    /// A value the rules need is absent.
    #[error("glb JSON has no {0}")]
    Missing(&'static str),
}

/// Reads the first mesh primitive of a `.glb`: its position bounds, vertex count and triangle count.
///
/// # Errors
///
/// Returns [`GlbError`] when the header, the JSON chunk or the needed accessor values are missing.
pub fn read_glb_summary(bytes: &[u8]) -> Result<MeshSummary, GlbError> {
    let json = json_chunk(bytes)?;
    let doc: Value = serde_json::from_slice(json).map_err(|e| GlbError::Json(e.to_string()))?;
    summary_from_json(&doc)
}

fn json_chunk(bytes: &[u8]) -> Result<&[u8], GlbError> {
    if bytes.get(0..4) != Some(MAGIC) || u32_at(bytes, 4) != Some(2) {
        return Err(GlbError::NotGlb);
    }
    let len = u32_at(bytes, 12).ok_or(GlbError::MissingJson)? as usize;
    if u32_at(bytes, 16) != Some(JSON_CHUNK) {
        return Err(GlbError::MissingJson);
    }
    bytes.get(20..20 + len).ok_or(GlbError::MissingJson)
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let raw: [u8; 4] = bytes.get(at..at + 4)?.try_into().ok()?;
    Some(u32::from_le_bytes(raw))
}

fn summary_from_json(doc: &Value) -> Result<MeshSummary, GlbError> {
    let prim = doc
        .pointer("/meshes/0/primitives/0")
        .ok_or(GlbError::Missing("meshes[0].primitives[0]"))?;
    let position = prim
        .pointer("/attributes/POSITION")
        .and_then(Value::as_u64)
        .ok_or(GlbError::Missing("attributes.POSITION"))?;
    let accessor = accessor_at(doc, position)?;
    let vertices = count_of(accessor)?;
    let indexed = match prim.get("indices").and_then(Value::as_u64) {
        Some(index) => count_of(accessor_at(doc, index)?)?,
        None => vertices,
    };
    Ok(MeshSummary {
        min: vec3(accessor, "min")?,
        max: vec3(accessor, "max")?,
        vertices,
        triangles: indexed / 3,
    })
}

fn accessor_at(doc: &Value, index: u64) -> Result<&Value, GlbError> {
    let list = doc.get("accessors").and_then(Value::as_array);
    list.and_then(|list| list.get(usize::try_from(index).ok()?))
        .ok_or(GlbError::Missing("accessor"))
}

fn count_of(accessor: &Value) -> Result<u32, GlbError> {
    accessor
        .get("count")
        .and_then(Value::as_u64)
        .and_then(|count| u32::try_from(count).ok())
        .ok_or(GlbError::Missing("accessor count"))
}

fn vec3(accessor: &Value, key: &'static str) -> Result<[f32; 3], GlbError> {
    let list = accessor
        .get(key)
        .and_then(Value::as_array)
        .ok_or(GlbError::Missing(key))?;
    if list.len() != 3 {
        return Err(GlbError::Missing(key));
    }
    let mut out = [0.0_f32; 3];
    for (slot, value) in out.iter_mut().zip(list) {
        *slot = value.as_f64().ok_or(GlbError::Missing(key))? as f32;
    }
    Ok(out)
}
