//! # OPTS OMSI `.rdy` files (`opts-omsi-rdy`)
//!
//! Reader for `.rdy` files: the cached terrain mesh of a map tile (`tile_<x>_<y>.map.terrain_N.rdy`).
//! The spec (`docs/src/formats/text/misc-types.md`) says the container is the `.o3d` format, and the
//! installation agrees: the headers are `84 19 05 01` or `84 19 07 01`, then a 4-byte stamp and
//! the `.o3d` vertex chunk `0x17`. So this crate does not parse the bytes itself. It delegates to
//! [`opts_omsi_binary::formats::o3d`] and exposes the result under the `.rdy` name.
//!
//! Pure in-memory parser over a byte slice: no file I/O, no engine (ADR-0002). Census and header
//! evidence: `docs/src/formats/text/misc-types.md#rdy`. Reader issue: OPTS-110.

#![warn(missing_docs)]
#![deny(unsafe_code)]

pub use opts_omsi_binary::formats::o3d::{O3d as RdyMesh, O3dParseError as RdyParseError};

/// The file extension this crate is for, without the dot.
pub const EXTENSION: &str = "rdy";

/// Parses the bytes of a `.rdy` file into its terrain mesh.
///
/// The bytes are read with the `.o3d` reader, including its repairs for damaged files (leading
/// junk before the magic, text-mode transfer damage). A repaired file parses; the mesh does not
/// say that a repair happened.
///
/// # Errors
///
/// Returns [`RdyParseError`] for a truncated input, a wrong magic, an unsupported version, an
/// unknown chunk, or a face index outside the vertex buffer. It never panics on malformed input.
pub fn parse(bytes: &[u8]) -> Result<RdyMesh, RdyParseError> {
    opts_omsi_binary::formats::o3d::parse(bytes)
}
