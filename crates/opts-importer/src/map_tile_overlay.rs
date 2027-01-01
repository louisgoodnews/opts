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
/// crate boundaries (OPTS-243 option b, M-0177).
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
/// [`MapTileRecord`], avoiding a second parse of the base tile bytes (OPTS-243 option b).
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
#[path = "map_tile_overlay/tests/unit.rs"]
mod tests;
