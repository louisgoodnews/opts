//! The TOML form of a native tile: the reader and writer of [`NativeTile`].
//!
//! Integer IDs are TOML integers, so they must lie in `1..=i64::MAX` (decision 0063). Both the
//! reader and the writer check the range and return an error; neither panics.

use crate::native_tile::NativeTile;

/// Smallest integer ID a native file may hold (decision 0063).
pub const ID_MIN: u64 = 1;
/// Largest integer ID a native file may hold: the largest TOML integer (decision 0063).
pub const ID_MAX: u64 = i64::MAX as u64;

/// A native tile file could not be read or written.
#[derive(Debug, thiserror::Error)]
pub enum NativeTileError {
    /// The text is not a valid native tile (syntax, or a field of the wrong type).
    #[error("native tile does not parse: {0}")]
    Parse(#[from] toml::de::Error),
    /// The tile cannot be written as TOML.
    #[error("native tile does not serialise: {0}")]
    Write(#[from] toml::ser::Error),
    /// An object ID is outside `1..=i64::MAX` (decision 0063).
    #[error("object id {0} is outside 1 to i64::MAX (decision 0063)")]
    IdOutOfRange(u64),
}

fn check_ids(tile: &NativeTile) -> Result<(), NativeTileError> {
    match tile
        .objects
        .iter()
        .find(|o| !(ID_MIN..=ID_MAX).contains(&o.id_code))
    {
        Some(o) => Err(NativeTileError::IdOutOfRange(o.id_code)),
        None => Ok(()),
    }
}

impl NativeTile {
    /// Reads a tile from its TOML text.
    ///
    /// # Errors
    /// The text is not valid TOML for this schema, or an ID is outside `1..=i64::MAX`.
    pub fn from_toml(text: &str) -> Result<Self, NativeTileError> {
        let tile: Self = toml::from_str(text)?;
        check_ids(&tile)?;
        Ok(tile)
    }

    /// Writes the tile as TOML text (LF line endings, the native convention).
    ///
    /// # Errors
    /// An ID is outside `1..=i64::MAX`, or a value cannot be represented in TOML.
    pub fn to_toml(&self) -> Result<String, NativeTileError> {
        check_ids(self)?;
        Ok(toml::to_string(self)?)
    }
}

#[cfg(test)]
#[path = "native_tile_tests.rs"]
mod tests;
