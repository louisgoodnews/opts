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
mod tests {
    use super::friendly_name;

    #[test]
    fn the_first_parameter_of_the_block_is_the_name() {
        assert_eq!(
            friendly_name(b"[friendlyname]\nAnna Schmidt\n").as_deref(),
            Some("Anna Schmidt")
        );
    }

    #[test]
    fn the_keyword_matches_ignoring_ascii_case() {
        assert_eq!(
            friendly_name(b"[FriendlyName]\nBob\n").as_deref(),
            Some("Bob")
        );
    }

    #[test]
    fn surrounding_whitespace_is_trimmed() {
        assert_eq!(
            friendly_name(b"[friendlyname]\n   Carla   \n").as_deref(),
            Some("Carla")
        );
    }

    #[test]
    fn a_blank_name_and_a_missing_block_give_none() {
        assert_eq!(friendly_name(b"[friendlyname]\n   \n"), None);
        assert_eq!(friendly_name(b"[friendlyname]\n"), None);
        assert_eq!(friendly_name(b"[mass]\n9.0\n"), None);
        assert_eq!(friendly_name(b""), None);
    }

    #[test]
    fn the_first_matching_block_wins() {
        assert_eq!(
            friendly_name(b"[friendlyname]\nFirst\n[friendlyname]\nSecond\n").as_deref(),
            Some("First")
        );
    }
}
