//! The Chrono overlays of a map tile (M-0177 S7c1). An overlay is applied to the parser's tile
//! ([`MapTile::apply_overlay`]) and the result is copied into the record, so no overlay logic
//! lives on the records. A tile without overlays is parsed once, as `map_tile_from_bytes` does.

use opts_model::MapTileRecord;
use opts_omsi::formats::chrono::TileOverlay;
use opts_omsi::formats::map::MapTile;

use crate::map_tile::map_tile_from_parsed;
use crate::ScanError;

/// One overlay file of a tile, as the caller read it, in application order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverlayFile {
    /// The file's bytes and the name of its folder (the tile's warnings name it).
    Read {
        /// The folder name of the overlay file.
        folder: String,
        /// The file's bytes.
        bytes: Vec<u8>,
    },
    /// The file could not be read. The text is the warning the tile gets.
    Unreadable(String),
}

/// Opaque handle holding a parsed base map tile without exposing `opts-omsi` types across
/// crate boundaries (ISS-243 option b, M-0177).
#[derive(Debug, Clone)]
pub struct PrefetchedMapTile(MapTile);

impl PrefetchedMapTile {
    /// Parses base tile bytes into an opaque prefetched tile handle.
    ///
    /// # Errors
    /// The base bytes are not a readable map tile.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ScanError> {
        MapTile::parse(bytes)
            .map(Self)
            .map_err(|e| ScanError(e.to_string()))
    }

    /// Converts the prefetched base tile directly into a [`MapTileRecord`] (no overlays).
    #[must_use]
    pub fn into_record(self) -> MapTileRecord {
        map_tile_from_parsed(&self.0)
    }

    /// Applies `overlays` in order to the prefetched base tile and converts to a record.
    #[must_use]
    pub fn into_record_with_overlays(mut self, overlays: &[OverlayFile]) -> MapTileRecord {
        apply_overlays_to_parsed(&mut self.0, overlays)
    }
}

/// Applies `overlays` in order to an already-parsed [`MapTile`] and converts the result into a
/// [`MapTileRecord`], avoiding a second parse of the base tile bytes (ISS-243 option b).
#[must_use]
pub fn apply_overlays_to_parsed(tile: &mut MapTile, overlays: &[OverlayFile]) -> MapTileRecord {
    for overlay in overlays {
        match overlay {
            OverlayFile::Read { folder, bytes } => apply_one(tile, folder, bytes),
            OverlayFile::Unreadable(warning) => tile.warnings.push(warning.clone()),
        }
    }
    map_tile_from_parsed(tile)
}

/// Parses the base tile (or starts from an empty tile when there is no base file), applies the
/// overlays in order and copies the result into the record. An unreadable overlay adds its
/// warning and is skipped.
///
/// # Errors
/// The base bytes are not a readable map tile.
pub fn map_tile_with_overlays(
    base: Option<&[u8]>,
    overlays: &[OverlayFile],
) -> Result<MapTileRecord, ScanError> {
    let mut tile = match base {
        Some(bytes) => MapTile::parse(bytes).map_err(|e| ScanError(e.to_string()))?,
        None => MapTile::default(),
    };
    Ok(apply_overlays_to_parsed(&mut tile, overlays))
}

/// Applies one overlay file to the parser's tile and adds its warnings, prefixed with the folder.
fn apply_one(tile: &mut MapTile, folder: &str, bytes: &[u8]) {
    let overlay = TileOverlay::parse(bytes);
    if tile.version.is_none() {
        tile.version = overlay.version;
    }
    let report = tile.apply_overlay(&overlay);
    tile.warnings.extend(
        overlay
            .warnings
            .iter()
            .chain(&report.warnings)
            .map(|w| format!("Chrono {folder}: {w}")),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map_tile::map_tile_from_bytes;

    const BASE: &str = "[version]\n14\n\n[object]\n0\nSceneryobjects\\a.sco\n100\n10\n20\n0\n\
90\n0\n0\n0\nObject Nr. 1\n\n[object]\n0\nSceneryobjects\\b.sco\n101\n30\n40\n0\n90\n0\n0\n0\n\
Object Nr. 2\n\n[rule]\n0\ntrafficdensity\n1.0\n0\n\n";

    fn read(folder: &str, text: &str) -> OverlayFile {
        OverlayFile::Read {
            folder: folder.into(),
            bytes: text.as_bytes().to_vec(),
        }
    }

    #[test]
    fn an_overlay_tile_equals_the_parser_after_apply_overlay() {
        let overlay = "[selobject]\n100\n[delete]\n";
        let mut parsed = MapTile::from_text(BASE).unwrap();
        parsed.apply_overlay(&TileOverlay::from_text(overlay));
        let expected = map_tile_from_parsed(&parsed);
        let got = map_tile_with_overlays(Some(BASE.as_bytes()), &[read("map", overlay)]).unwrap();
        assert_eq!(got, expected);
        assert_eq!(got.objects.len(), 1);
        assert_eq!(got.objects[0].id_code, 101);
    }

    #[test]
    fn a_tile_without_overlays_equals_one_parse() {
        let got = map_tile_with_overlays(Some(BASE.as_bytes()), &[]).unwrap();
        assert_eq!(got, map_tile_from_bytes(BASE.as_bytes()).unwrap());
    }

    #[test]
    fn an_unreadable_overlay_warns_in_its_place() {
        let overlays = [
            OverlayFile::Unreadable("Chrono overlay x unreadable: gone".into()),
            read("day2", "[selobject]\n101\n[delete]\n"),
        ];
        let got = map_tile_with_overlays(Some(BASE.as_bytes()), &overlays).unwrap();
        assert_eq!(
            got.warnings.first().unwrap(),
            "Chrono overlay x unreadable: gone"
        );
        assert_eq!(got.objects.len(), 1);
        assert_eq!(got.objects[0].id_code, 100);
    }

    #[test]
    fn a_chrono_only_tile_starts_empty_and_takes_the_overlay_version() {
        let got = map_tile_with_overlays(None, &[read("new", "[version]\n12\n\n")]).unwrap();
        assert_eq!(got.version, Some(12));
        assert!(got.objects.is_empty());
    }

    #[test]
    fn apply_overlays_to_parsed_matches_full_parse() {
        let overlay = "[selobject]\n100\n[delete]\n";
        let mut parsed = MapTile::from_text(BASE).unwrap();
        let reused = apply_overlays_to_parsed(&mut parsed, &[read("map", overlay)]);
        let reparsed =
            map_tile_with_overlays(Some(BASE.as_bytes()), &[read("map", overlay)]).unwrap();
        assert_eq!(reused, reparsed);
    }
}
