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
mod tests {
    use super::*;

    const TILE: &str = "[version]\n14\n\n[terrain]\n\n[water]\n\n[variable_terrain]\n\n\
[variable_terrainlightmap]\n\n[object]\n0\nSceneryobjects\\Generic\\car_park.sco\n42\n\
150.5\n120.25\n5.0\n90\n3\n-2\n1\nlabel\n\n[object]\n1\nSceneryobjects\\Generic\\house.sco\n\
43\n1\n2\n0\n10\n0\n0\n0\n";

    #[test]
    fn the_header_flags_copy_the_parser_values() {
        let parsed = MapTile::from_text(TILE).unwrap();
        let r = map_tile_from_parsed(&parsed);
        assert_eq!(r.version, Some(14));
        assert!(r.has_terrain && r.has_water);
        assert!(r.has_variable_terrain && r.has_variable_terrain_lightmap);
        assert_eq!(r.terrain_aligned, parsed.terrain_aligned);
        assert_eq!(r.var_parents, parsed.var_parents);
        assert_eq!(r.warnings, parsed.warnings);
    }

    #[test]
    fn every_object_field_matches_the_parser() {
        let parsed = MapTile::from_text(TILE).unwrap();
        let r = map_tile_from_parsed(&parsed);
        assert_eq!(r.objects.len(), parsed.objects.len());
        for (rec, o) in r.objects.iter().zip(&parsed.objects) {
            assert_eq!(rec.flag, o.flag);
            assert_eq!(rec.sco_file, o.sco_file);
            assert_eq!(rec.id_code, o.id_code);
            assert_eq!(rec.position, [o.position.x, o.position.y, o.position.z]);
            assert_eq!(rec.heading_deg, o.heading_deg);
            assert_eq!(rec.pitch_deg, o.pitch_deg);
            assert_eq!(rec.roll_deg, o.roll_deg);
            assert_eq!(rec.string_vars, o.string_vars);
        }
        assert_eq!(r.objects[0].position, [150.5, 120.25, 5.0]);
        assert_eq!(r.objects[0].pitch_deg, Some(3.0));
        assert_eq!(r.objects[1].pitch_deg, Some(0.0));
    }

    #[test]
    fn bytes_and_text_give_the_same_record() {
        let from_bytes = map_tile_from_bytes(TILE.as_bytes()).unwrap();
        let from_text = map_tile_from_parsed(&MapTile::from_text(TILE).unwrap());
        assert_eq!(from_bytes, from_text);
    }

    #[test]
    fn a_v10_object_has_no_pitch_or_roll() {
        let text = "[version]\n10\n\n[object]\n0\nSceneryobjects\\a.sco\n7\n1\n2\n3\n90\n0\n";
        let parsed = MapTile::from_text(text).unwrap();
        let r = map_tile_from_parsed(&parsed);
        assert_eq!(r.version, Some(10));
        assert_eq!(r.objects[0].pitch_deg, None);
        assert_eq!(r.objects[0].roll_deg, None);
        assert_eq!(r.objects[0].pitch_deg, parsed.objects[0].pitch_deg);
    }
}
