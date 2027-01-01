//! The header and the placed objects of a map tile (M-0177 S6b1): copies the tile parser's
//! fields into `opts-model` records, one by one. No value is changed; the parser stays the source.
//! The splines are copied by [`crate::map_spline::spline_instance_from`].

use opts_model::{MapObjectRecord, MapTileRecord};
use opts_omsi::formats::map::{MapObjectInstance, MapTile};

use crate::map_spline::spline_instance_from;
use crate::map_tile_attach::{attached_object_from, spline_attachment_from};
use crate::map_tile_rules::rule_from;
use crate::ScanError;

/// Parses the bytes of a tile file and copies it into the record.
///
/// # Errors
/// The bytes are not a readable map tile.
pub fn map_tile_from_bytes(bytes: &[u8]) -> Result<MapTileRecord, ScanError> {
    let tile = MapTile::parse(bytes).map_err(|e| ScanError(e.to_string()))?;
    Ok(map_tile_from_parsed(&tile))
}

/// Copies a parsed tile (header, objects and splines) into the record.
#[must_use]
pub fn map_tile_from_parsed(tile: &MapTile) -> MapTileRecord {
    MapTileRecord {
        version: tile.version,
        has_terrain: tile.has_terrain,
        has_water: tile.has_water,
        has_variable_terrain: tile.has_variable_terrain,
        has_variable_terrain_lightmap: tile.has_variable_terrain_lightmap,
        terrain_aligned: tile.terrain_aligned.clone(),
        objects: tile.objects.iter().map(object_from).collect(),
        splines: tile.splines.iter().map(spline_instance_from).collect(),
        rules: tile.rules.iter().map(rule_from).collect(),
        spline_attachments: tile
            .spline_attachments
            .iter()
            .map(spline_attachment_from)
            .collect(),
        attached_objects: tile
            .attached_objects
            .iter()
            .map(attached_object_from)
            .collect(),
        warnings: tile.warnings.clone(),
        var_parents: tile.var_parents.clone(),
    }
}

/// Copies one parsed placed object into the record, field by field.
#[must_use]
pub fn object_from(o: &MapObjectInstance) -> MapObjectRecord {
    MapObjectRecord {
        flag: o.flag,
        sco_file: o.sco_file.clone(),
        id_code: o.id_code,
        position: [o.position.x, o.position.y, o.position.z],
        heading_deg: o.heading_deg,
        pitch_deg: o.pitch_deg,
        roll_deg: o.roll_deg,
        string_vars: o.string_vars.clone(),
    }
}

#[cfg(test)]
#[path = "map_tile/tests/unit.rs"]
mod tests;
