//! Undo for a tile document: every applied move is recorded with the position it replaced.
//! There is no redo; a new move after an undo simply continues from the restored state.

use crate::tile::{EditError, TileDocument};

/// One applied move: the object and the position it had before.
#[derive(Debug, Clone, PartialEq)]
struct Applied {
    id_code: u64,
    from: [f32; 3],
}

/// The undo stack of one document.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct History {
    applied: Vec<Applied>,
}

impl History {
    /// An empty history.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Moves an object and records the move. A refused move records nothing.
    ///
    /// # Errors
    /// The document refuses the move (see [`TileDocument::move_object`]).
    pub fn move_object(
        &mut self,
        doc: &mut TileDocument,
        id_code: u64,
        to: [f32; 3],
    ) -> Result<(), EditError> {
        let from = doc.move_object(id_code, to)?;
        self.applied.push(Applied { id_code, from });
        Ok(())
    }

    /// Undoes the last recorded move. Returns `false` when there is nothing to undo.
    ///
    /// # Errors
    /// The document refuses the restore; the record is kept in that case.
    pub fn undo(&mut self, doc: &mut TileDocument) -> Result<bool, EditError> {
        let Some(last) = self.applied.last() else {
            return Ok(false);
        };
        doc.move_object(last.id_code, last.from)?;
        self.applied.pop();
        Ok(true)
    }

    /// The number of moves that can be undone.
    #[must_use]
    pub fn len(&self) -> usize {
        self.applied.len()
    }

    /// Whether there is nothing to undo.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.applied.is_empty()
    }
}
