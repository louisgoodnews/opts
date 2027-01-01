//! Friendly name of a human or other text-described file: the first parameter of the first
//! `[friendlyname]` block (keyword matched ignoring ASCII case).

use opts_omsi::formats::text::{decode_bytes, scan_blocks};

/// The trimmed first parameter of the first `[friendlyname]` block, or `None` when there is no
/// such block, the block has no parameter, or the parameter is blank.
#[must_use]
pub fn friendly_name(bytes: &[u8]) -> Option<String> {
    let blocks = scan_blocks(&decode_bytes(bytes));
    blocks
        .iter()
        .find(|b| b.keyword.eq_ignore_ascii_case("friendlyname"))
        .and_then(|b| b.parameters.first())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

#[cfg(test)]
#[path = "friendly/tests/unit.rs"]
mod tests;
