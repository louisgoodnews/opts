//! A tile as the tile build holds it (M-0177 S7c1): the record, and its element lists in the
//! parser's types for the consumers that S7c2 has not moved yet.

use opts_importer::map_tile::map_tile_from_bytes;
use opts_importer::map_tile_elements::TileElements;
use opts_model::MapTileRecord;

/// A tile of the build: the record and its element lists. The consumers read the header from
/// `record` and the element lists from `elements`; `elements` is the boundary of S7c1.
#[derive(Debug, Clone)]
pub struct TileParts {
    /// The record: the header fields and every element list in the native types.
    pub record: MapTileRecord,
    /// The element lists in the parser's types (S7c2 removes this field with its consumers).
    pub elements: TileElements,
}

impl TileParts {
    /// Splits a record into the build's tile. The element lists are converted once, here.
    #[must_use]
    pub fn new(record: MapTileRecord) -> Self {
        let elements = TileElements::from_record(&record);
        Self { record, elements }
    }

    /// Parses the bytes of a tile file into the build's tile.
    ///
    /// # Errors
    /// The bytes are not a readable map tile.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, opts_importer::ScanError> {
        map_tile_from_bytes(bytes).map(Self::new)
    }
}
