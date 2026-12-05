//! First-block values of a `.bus` manifest that the catalogue reads. The first block of a
//! keyword wins, keywords match ignoring ASCII case, and a value is the first parameter, trimmed,
//! with an empty one counted as absent. The parsed fields keep the parser's own rules.

use opts_model::BusRecord;
use opts_omsi::formats::text::{scan_blocks, OmsiBlock};

/// Fills the first-block fields of `record` from the decoded text of the manifest.
pub(super) fn apply_first_blocks(text: &str, record: &mut BusRecord) {
    let blocks = scan_blocks(text);
    record.vehicle_type_raw = first_param(&blocks, "type");
    record.couple_back_raw = first_param(&blocks, "couple_back");
    record.couple_front_raw = first_param(&blocks, "couple_front");
    record.script_share_block = blocks
        .iter()
        .any(|b| b.keyword.eq_ignore_ascii_case("scriptshare"));
}

fn first_param(blocks: &[OmsiBlock], key: &str) -> Option<String> {
    blocks
        .iter()
        .find(|b| b.keyword.eq_ignore_ascii_case(key))
        .and_then(|b| b.parameters.first())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

#[cfg(test)]
mod tests {
    use super::super::bus_from_bytes;

    #[test]
    fn the_first_type_block_is_kept_as_written() {
        let r = bus_from_bytes(b"[type]\n02\n[type]\n0\n").unwrap();
        assert_eq!(r.vehicle_type_raw.as_deref(), Some("02"));
        assert_eq!(r.vehicle_type, Some(0));
    }

    #[test]
    fn the_first_couple_block_wins_and_empty_counts_as_absent() {
        let r = bus_from_bytes(b"[couple_back]\n\n[couple_back]\nTrailer.bus\n").unwrap();
        assert_eq!(r.couple_back_raw, None);
        assert_eq!(r.couple_back.as_deref(), Some("Trailer.bus"));
        let r = bus_from_bytes(b"[Couple_Front]\n A.ovh \n[couple_front]\nB.bus\n").unwrap();
        assert_eq!(r.couple_front_raw.as_deref(), Some("A.ovh"));
    }

    #[test]
    fn the_scriptshare_keyword_matches_ignoring_case() {
        assert!(
            bus_from_bytes(b"[ScriptShare]\n")
                .unwrap()
                .script_share_block
        );
        assert!(!bus_from_bytes(b"[mass]\n9\n").unwrap().script_share_block);
    }
}
