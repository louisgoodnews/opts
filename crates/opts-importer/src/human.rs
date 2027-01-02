//! Human profiles (`.hum`), copied from the parser's `HumanProfile` field by field into the
//! records of `opts-model` (R3: the parser's values are copied, never re-derived). The parser
//! reads the file; this module only copies.

use opts_model::{HumanLinksRecord, HumanProfileRecord, WalkParamsRecord};
use opts_omsi::formats::humans as parser;

use crate::ScanError;

/// Parses a `.hum` file (CP1252, UTF-8 or UTF-16) with the parser and copies the result.
///
/// # Errors
/// A mandatory keyword is missing or a value is malformed (the parser's message).
pub fn human_profile_from_bytes(bytes: &[u8]) -> Result<HumanProfileRecord, ScanError> {
    parser::HumanProfile::parse(bytes)
        .map(|h| human_profile_from_parsed(&h))
        .map_err(|e| ScanError(e.to_string()))
}

/// Parses decoded `.hum` text with the parser and copies the result.
///
/// # Errors
/// A mandatory keyword is missing or a value is malformed (the parser's message).
pub fn human_profile_from_text(text: &str) -> Result<HumanProfileRecord, ScanError> {
    parser::HumanProfile::from_text(text)
        .map(|h| human_profile_from_parsed(&h))
        .map_err(|e| ScanError(e.to_string()))
}

/// The record of a parsed profile, copied field by field.
#[must_use]
pub fn human_profile_from_parsed(h: &parser::HumanProfile) -> HumanProfileRecord {
    HumanProfileRecord {
        model: h.model.clone(),
        seat_height_m: h.seat_height_m,
        feet_dist_m: h.feet_dist_m,
        height_m: h.height_m,
        links: HumanLinksRecord {
            hip: h.links.hip.to_array(),
            knee: h.links.knee.to_array(),
            waist: h.links.waist.to_array(),
            shoulder: h.links.shoulder.to_array(),
            elbow: h.links.elbow.to_array(),
            neck: h.links.neck.to_array(),
            hand: h.links.hand.to_array(),
            finger: h.links.finger.to_array(),
        },
        walk: WalkParamsRecord {
            stride_m: h.walk.stride_m,
            upper_arm_beta_deg: h.walk.upper_arm_beta_deg,
            arm_swing: h.walk.arm_swing,
            hip_sway: h.walk.hip_sway,
            waist_sway: h.walk.waist_sway,
        },
        voice: h.voice.clone(),
        mass_tonnes: h.mass_tonnes,
        age_years: h.age_years,
    }
}

#[cfg(test)]
#[path = "human/tests/unit.rs"]
mod tests;
