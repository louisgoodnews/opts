//! `opts-edit`: the editor's document layer (M-0051, [ADR-0060](../../../docs/src/adr/0060-editor-implementation-decisions.md)).
//!
//! Pure: documents, and later commands, undo and validation, over the native model of
//! `opts-model`. No Bevy and no file I/O; the editor's viewport and panels live in `opts-game`.
//! This is the S1 skeleton: a tile document with its one structural check (unique object IDs).

#![warn(missing_docs)]
#![deny(unsafe_code)]

pub mod tile;

pub use tile::{EditError, TileDocument};
