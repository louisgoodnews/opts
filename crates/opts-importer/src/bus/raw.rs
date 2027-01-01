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
#[path = "raw/tests/unit.rs"]
mod tests;
