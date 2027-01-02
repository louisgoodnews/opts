//! Unit tests of `opts-world-load/src/traffic/ai_script/fallback.rs`.

use std::path::Path;

use super::{drives_by_fallback, is_fallback};

#[test]
fn listed_road_vehicles_match_whatever_their_case_or_slashes() {
    assert!(is_fallback(Path::new(
        "/omsi/Vehicles/TH_MB_SK/TH_MB_SK_Pritsche.bus"
    )));
    assert!(is_fallback(Path::new(
        "/omsi/vehicles/th_mb_sk/th_mb_sk_pritsche.bus"
    )));
    assert!(!is_fallback(Path::new(
        "/omsi/Vehicles/DAF_XF_105/DAF_XF_105.bus"
    )));
    // Trams and trains are not road vehicles and keep the table.
    assert!(!is_fallback(Path::new(
        "/omsi/Vehicles/HH109_U-Bahn DT4/DT4.ovh"
    )));
}

#[test]
fn only_an_unscheduled_listed_vehicle_drives_from_its_script() {
    let listed = Path::new("/omsi/Vehicles/TH_MB_SK/TH_MB_SK_Pritsche.bus");
    let unlisted = Path::new("/omsi/Vehicles/DAF_XF_105/DAF_XF_105.bus");
    assert!(drives_by_fallback(false, listed));
    assert!(!drives_by_fallback(true, listed));
    assert!(!drives_by_fallback(false, unlisted));
}
