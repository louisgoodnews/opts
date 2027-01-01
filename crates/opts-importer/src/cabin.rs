//! Passenger cabin scan: whether a cabin layout file declares a driver position.

use opts_omsi::formats::text::{decode_bytes, scan_blocks};

/// Whether the bytes of a passenger cabin file declare a `[drivpos]` block (keyword matched
/// ignoring ASCII case).
#[must_use]
pub fn has_drivpos(bytes: &[u8]) -> bool {
    scan_blocks(&decode_bytes(bytes))
        .iter()
        .any(|b| b.keyword.eq_ignore_ascii_case("drivpos"))
}

#[cfg(test)]
#[path = "cabin/tests/unit.rs"]
mod tests;
