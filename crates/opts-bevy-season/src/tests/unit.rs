//! Unit tests of `opts-bevy-season/src/lib.rs`.

use super::*;

#[test]
fn winter_is_october_to_march() {
    assert!(winter_half_year(1) && winter_half_year(3) && winter_half_year(11));
    assert!(!winter_half_year(4) && !winter_half_year(9));
}

#[test]
fn snow_is_the_snowing_precipitation_type() {
    assert!(snows(2.0));
    assert!(!snows(0.0) && !snows(1.0));
}

#[test]
fn snow_variants_come_first_only_under_snow_cover() {
    let base = [PathBuf::from("obj/texture")];
    assert!(variant_folders(&base, false).is_empty());
    let v = variant_folders(&base, true);
    assert_eq!(v[0], PathBuf::from("obj/texture/WinterSnowfall"));
    assert_eq!(v[1], PathBuf::from("obj/texture/WinterSnow"));
}

#[test]
fn the_snow_cover_flag_round_trips() {
    set_snow_cover(true);
    assert!(snow_cover());
    set_snow_cover(false);
    assert!(!snow_cover());
}
