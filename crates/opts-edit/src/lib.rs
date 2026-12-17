//! `opts-edit`: the editor's document layer (M-0051, [ADR-0060](../../../docs/src/adr/0060-editor-implementation-decisions.md)).
//!
//! No Bevy. The document model ([`tile`]) and its undo ([`history`]) are pure. File access is
//! confined to [`io`]: the native load and the atomic save ([files and fidelity §4](../../../docs/src/editor/files-and-fidelity.md)).
//! The editor's viewport and panels live in `opts-game`.

#![warn(missing_docs)]
#![deny(unsafe_code)]

pub mod history;
pub mod io;
pub mod project;
pub mod tile;

pub use history::History;
pub use io::{load_tile, save_tile, IoError};
pub use project::{Project, ProjectError, RecoveryReport};
pub use tile::{EditError, TileDocument};
