//! Map scan: parses one `global.cfg` map manifest with `opts-omsi` and returns the [`MapRecord`]
//! (names, description, tile count, depot, years and entry points, in file order).

use opts_model::{MapEntryPointRecord, MapRecord};
use opts_omsi::formats::map::MapManifest;

use crate::ScanError;

/// Parses the bytes of a `global.cfg` into a [`MapRecord`]. The parser decodes the encoding.
///
/// # Errors
/// The bytes are not a readable map manifest.
pub fn map_from_bytes(bytes: &[u8]) -> Result<MapRecord, ScanError> {
    let manifest = MapManifest::parse(bytes).map_err(|e| ScanError(e.to_string()))?;
    Ok(map_from_manifest(&manifest))
}

/// Converts a parsed manifest into its native record.
#[must_use]
pub fn map_from_manifest(m: &MapManifest) -> MapRecord {
    MapRecord {
        name: m.name.clone(),
        friendly_name: m.friendly_name.clone(),
        description: m.description.clone(),
        tile_count: m.tiles.len(),
        standard_depot: m.standard_depot.clone(),
        years: m.years,
        entry_points: m
            .entry_points
            .iter()
            .map(|e| MapEntryPointRecord {
                name: e.name.clone(),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GLOBAL: &str = "[name]\nGrundorf\n[friendlyname]\nGrundorf\n[description]\nA small map.\n[end]\n[standarddepot]\nGrundorf\n[map]\n0\n0\ntile_0_0.map\n[map]\n0\n-1\ntile_0_-1.map\n";

    #[test]
    fn a_manifest_yields_names_tiles_and_depot() {
        let r = map_from_bytes(GLOBAL.as_bytes()).unwrap();
        assert_eq!(r.name, "Grundorf");
        assert_eq!(r.friendly_name.as_deref(), Some("Grundorf"));
        assert_eq!(r.description, vec!["A small map."]);
        assert_eq!(r.tile_count, 2);
        assert_eq!(r.standard_depot.as_deref(), Some("Grundorf"));
        assert!(r.entry_points.is_empty());
    }
}
