//! The TOML form of a native tile: the reader and writer of [`NativeTile`].

use crate::native_tile::NativeTile;

/// A native tile file could not be read or written.
#[derive(Debug, thiserror::Error)]
pub enum NativeTileError {
    /// The text is not a valid native tile (syntax, or a field of the wrong type).
    #[error("native tile does not parse: {0}")]
    Parse(#[from] toml::de::Error),
    /// The tile cannot be written as TOML (for example an `id_code` above `i64::MAX`).
    #[error("native tile does not serialise: {0}")]
    Write(#[from] toml::ser::Error),
}

impl NativeTile {
    /// Reads a tile from its TOML text.
    ///
    /// # Errors
    /// The text is not valid TOML for this schema.
    pub fn from_toml(text: &str) -> Result<Self, NativeTileError> {
        Ok(toml::from_str(text)?)
    }

    /// Writes the tile as TOML text (LF line endings, the native convention).
    ///
    /// # Errors
    /// A value cannot be represented in TOML.
    pub fn to_toml(&self) -> Result<String, NativeTileError> {
        Ok(toml::to_string(self)?)
    }
}

#[cfg(test)]
#[path = "native_tile_tests.rs"]
mod tests;
