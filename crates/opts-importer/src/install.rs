//! Install-relative file lookup for the importer: the case-insensitive directory walk that the
//! engine crates use to resolve OMSI content paths (`Sceneryobjects\Foo\bar.sco`) on a
//! case-sensitive file system.
//!
//! The directory walk is [`opts_omsi_reader`]'s: its [`read_resolved`](opts_omsi_reader::read_resolved)
//! resolves a path with the same [`find_file`], so the implementation stays with the reader, the
//! layer below the importer. The importer re-exports the lookup so that engine crates name only
//! `opts-importer`. The path rules (separators, `..`, the escape check) are `opts-types`'s.

pub use opts_omsi_reader::{find_file, list_dir, walk, Listing};
