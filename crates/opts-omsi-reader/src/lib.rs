//! # OPTS OMSI file lookup and reading (`opts-omsi-reader`)
//!
//! The base of every OMSI file reader. It does two things and nothing else:
//!
//! * [`path`]: resolves an install-relative path (`\` and `/` are equivalent, case is ignored)
//!   against the install root. A `..` that climbs above the root is rejected, never clamped; the
//!   rejection is logged on the `opts_omsi_reader::escape` target.
//! * [`read`]: reads a resolved file into bytes, with one error type, [`ReadError`].
//!
//! No decoding, no format knowledge and no Bevy dependency. The text branch (`opts-omsi-scan`) and
//! the binary branch (`opts-omsi-binary`) build on this crate; the file-type crates build on those.

#![warn(missing_docs)]
#![deny(unsafe_code)]

pub mod path;
pub mod read;

pub use path::{components, escapes, find_file, list_dir, normalize, reject_escape, walk, Listing};
pub use read::{read_file, read_resolved, ReadError};
