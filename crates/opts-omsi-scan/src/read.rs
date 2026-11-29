//! Reading a text file from the install: the lookup and the byte read come from `opts-omsi-reader`,
//! the decoding from this crate.

use crate::decode::decode_bytes;
use opts_omsi_reader::{read_resolved, ReadError};
use std::path::Path;

/// Resolves the install-relative `rel` against `root` and decodes the file as text.
///
/// The lookup is [`opts_omsi_reader::find_file`]'s (case-insensitive, `\` and `/` equivalent) and a
/// `..` that climbs above `root` is rejected, not clamped. Decoding is [`decode_bytes`].
///
/// # Errors
/// The [`ReadError`] of [`opts_omsi_reader::read_resolved`]: [`ReadError::Escape`],
/// [`ReadError::NotFound`] or [`ReadError::Io`].
pub fn read_text_resolved(root: &Path, rel: &str) -> Result<String, ReadError> {
    read_resolved(root, rel).map(|bytes| decode_bytes(&bytes))
}
