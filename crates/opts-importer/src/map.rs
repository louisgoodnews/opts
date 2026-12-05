//! Map scan: parses one `global.cfg` map manifest with `opts-omsi` and returns the [`MapRecord`]
//! (names, description, tile count, depot, years, entry points and `ailists.cfg` vehicles).

use opts_model::{MapEntryPointRecord, MapRecord};
use opts_omsi::formats::map::MapManifest;
use opts_omsi::formats::text::decode_bytes;

use crate::ScanError;

/// Parses the bytes of a `global.cfg` into a [`MapRecord`], with the optional bytes of the
/// folder's `ailists.cfg`. The parser decodes the encoding.
///
/// # Errors
/// The `global.cfg` bytes are not a readable map manifest.
pub fn map_from_bytes(bytes: &[u8], ailists: Option<&[u8]>) -> Result<MapRecord, ScanError> {
    let manifest = MapManifest::parse(bytes).map_err(|e| ScanError(e.to_string()))?;
    let vehicles = ailists.map(ailist_vehicles).unwrap_or_default();
    Ok(map_from_manifest(&manifest, vehicles))
}

/// Reads the vehicle files of an `ailists.cfg`: the first tab-separated column of each line whose
/// trimmed value ends in `.bus` or `.ovh` (case-insensitive), trimmed, in file order. Duplicates
/// are kept.
#[must_use]
pub fn ailist_vehicles(bytes: &[u8]) -> Vec<String> {
    decode_bytes(bytes)
        .lines()
        .filter_map(|line| {
            let first = line.split('\t').next().unwrap_or("").trim();
            let lower = first.to_lowercase();
            (lower.ends_with(".bus") || lower.ends_with(".ovh")).then(|| first.to_string())
        })
        .collect()
}

/// Converts a parsed manifest and its `ailists.cfg` vehicles into the native record.
#[must_use]
pub fn map_from_manifest(m: &MapManifest, ailist_vehicles: Vec<String>) -> MapRecord {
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
        ailist_vehicles,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GLOBAL: &str = "[name]\nGrundorf\n[friendlyname]\nGrundorf\n[description]\nA small map.\n[end]\n[standarddepot]\nGrundorf\n[map]\n0\n0\ntile_0_0.map\n[map]\n0\n-1\ntile_0_-1.map\n";

    #[test]
    fn a_manifest_yields_names_tiles_and_depot() {
        let r = map_from_bytes(GLOBAL.as_bytes(), None).unwrap();
        assert_eq!(r.name, "Grundorf");
        assert_eq!(r.friendly_name.as_deref(), Some("Grundorf"));
        assert_eq!(r.description, vec!["A small map."]);
        assert_eq!(r.tile_count, 2);
        assert_eq!(r.standard_depot.as_deref(), Some("Grundorf"));
        assert!(r.entry_points.is_empty());
        assert!(r.ailist_vehicles.is_empty());
    }

    #[test]
    fn ailists_yield_bus_and_ovh_files_in_order_with_duplicates() {
        let ailists = b"Bus1.bus\t1\t2\nsign.cfg\nTram.OVH\t3\n  Bus1.bus \t4\nBus1.bus\n";
        let r = map_from_bytes(GLOBAL.as_bytes(), Some(ailists)).unwrap();
        assert_eq!(
            r.ailist_vehicles,
            vec!["Bus1.bus", "Tram.OVH", "Bus1.bus", "Bus1.bus"]
        );
    }

    #[test]
    fn a_vehicle_name_after_a_tab_is_not_a_reference() {
        // Only the first column counts: a `.bus` after a tab is not a vehicle line.
        assert!(ailist_vehicles(b"sign.cfg\tBus1.bus\n\n").is_empty());
    }
}
