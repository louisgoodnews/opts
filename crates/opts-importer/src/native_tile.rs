//! The one-tile importer (M-0051 S1): reads an OMSI map tile and writes its objects as a native
//! tile ([`opts_model::NativeTile`]). Only the objects are imported; see the native tile module
//! of `opts-model` for what is still open. Paths get forward slashes; no other value changes.

use opts_model::{MapObjectRecord, MapTileRecord, NativeObject, NativeTile};

use crate::map_tile::map_tile_from_bytes;
use crate::ScanError;

/// Imports the bytes of an OMSI tile file as a native tile.
///
/// # Errors
/// The bytes are not a readable map tile.
pub fn native_tile_from_bytes(bytes: &[u8]) -> Result<NativeTile, ScanError> {
    Ok(native_tile_from_record(&map_tile_from_bytes(bytes)?))
}

/// Copies the objects of an imported tile record into a native tile.
#[must_use]
pub fn native_tile_from_record(record: &MapTileRecord) -> NativeTile {
    NativeTile {
        objects: record.objects.iter().map(native_object_from).collect(),
        ..NativeTile::default()
    }
}

/// Copies one imported object into a native object, field by field.
#[must_use]
pub fn native_object_from(o: &MapObjectRecord) -> NativeObject {
    NativeObject {
        id_code: o.id_code,
        sco_file: o.sco_file.replace('\\', "/"),
        position: o.position,
        heading_deg: o.heading_deg,
        pitch_deg: o.pitch_deg,
        roll_deg: o.roll_deg,
        flag: o.flag,
        string_vars: o.string_vars.clone(),
    }
}

#[cfg(test)]
#[path = "native_tile/tests/unit.rs"]
mod tests;
