//! Pins the catalogue's vehicle facts for the first-block, raw-type and case rules.

use opts_importer::bus::bus_from_bytes;

use super::analysis::analyze_vehicle;

fn facts(text: &[u8]) -> super::analysis::VehicleFacts {
    analyze_vehicle(&bus_from_bytes(text).unwrap_or_default(), "fallback")
}

#[test]
fn only_the_raw_type_strings_two_and_three_are_rail_and_aircraft() {
    assert_eq!(facts(b"[type]\n2\n").class, Some("rail"));
    assert_eq!(facts(b"[type]\n 3 \n").class, Some("aircraft"));
    assert_eq!(facts(b"[type]\n02\n").class, Some("road"));
    assert_eq!(facts(b"[type]\n+2\n").class, Some("road"));
    assert_eq!(facts(b"[mass]\n9\n").class, Some("road"));
}

#[test]
fn the_first_type_and_couple_blocks_win_and_keywords_ignore_case() {
    let f = facts(b"[Type]\n2\n[type]\n0\n[Couple_Back]\nT.bus\n[couple_back]\nU.bus\n");
    assert_eq!(f.class, Some("rail"));
    assert_eq!(f.couple_back.as_deref(), Some("T.bus"));
    let f = facts(b"[couple_front]\nFront.OVH\n[couple_front]\nX.bus\n");
    assert!(f.refs.contains(&("trailer_front", "Front.OVH".to_string())));
}

#[test]
fn scriptshare_is_found_in_any_case() {
    assert!(facts(b"[ScriptShare]\n").script_share);
    assert!(!facts(b"[mass]\n9\n").script_share);
}
