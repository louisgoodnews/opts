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
mod tests {
    use super::has_drivpos;

    #[test]
    fn a_cabin_with_a_drivpos_block_has_one_whatever_the_case() {
        assert!(has_drivpos(b"[passpos]\n1\n[DrivPos]\n1\n"));
    }

    #[test]
    fn a_cabin_without_a_drivpos_block_has_none() {
        assert!(!has_drivpos(b"[passpos]\n1\n"));
        assert!(!has_drivpos(b""));
    }
}
