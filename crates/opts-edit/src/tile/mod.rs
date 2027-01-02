//! The tile document: a native tile that the editor holds, with its checks and its moves.

use opts_model::{NativeObject, NativeTile};
use std::collections::HashSet;

/// An edit or a document check was refused.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum EditError {
    /// Two objects of one tile share an `id_code`.
    #[error("object id {0} appears more than once in the tile")]
    DuplicateId(u64),
    /// The tile has no object with this `id_code`.
    #[error("the tile has no object with id {0}")]
    UnknownId(u64),
    /// A coordinate is NaN or infinite.
    #[error("a coordinate is not a finite number")]
    NonFinite,
}

/// A native tile as the editor holds it. Its objects have unique IDs; the constructor checks it.
#[derive(Debug, Clone, PartialEq)]
pub struct TileDocument {
    tile: NativeTile,
}

impl TileDocument {
    /// Wraps a native tile after checking that its object IDs are unique.
    ///
    /// # Errors
    /// [`EditError::DuplicateId`] names the first ID that appears twice.
    pub fn new(tile: NativeTile) -> Result<Self, EditError> {
        let mut seen = HashSet::with_capacity(tile.objects.len());
        for object in &tile.objects {
            if !seen.insert(object.id_code) {
                return Err(EditError::DuplicateId(object.id_code));
            }
        }
        Ok(Self { tile })
    }

    /// The tile as it is held.
    #[must_use]
    pub fn tile(&self) -> &NativeTile {
        &self.tile
    }

    /// The object with the given ID, when the tile has one.
    #[must_use]
    pub fn object(&self, id_code: u64) -> Option<&NativeObject> {
        self.tile.objects.iter().find(|o| o.id_code == id_code)
    }

    /// Moves an object to `to` and returns the position it had before.
    ///
    /// # Errors
    /// [`EditError::UnknownId`] when the tile has no such object; [`EditError::NonFinite`] when a
    /// coordinate is NaN or infinite. The tile is unchanged in both cases.
    pub fn move_object(&mut self, id_code: u64, to: [f32; 3]) -> Result<[f32; 3], EditError> {
        if !to.iter().all(|c| c.is_finite()) {
            return Err(EditError::NonFinite);
        }
        let object = self
            .tile
            .objects
            .iter_mut()
            .find(|o| o.id_code == id_code)
            .ok_or(EditError::UnknownId(id_code))?;
        Ok(std::mem::replace(&mut object.position, to))
    }

    /// Gives the tile back, for saving.
    #[must_use]
    pub fn into_tile(self) -> NativeTile {
        self.tile
    }
}

#[cfg(test)]
#[path = "tests/unit.rs"]
mod tests;
