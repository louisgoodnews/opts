//! Unit tests of `opts-importer/src/bus/raw.rs`.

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
