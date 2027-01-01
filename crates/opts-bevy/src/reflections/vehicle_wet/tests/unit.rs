//! Unit tests of `opts-bevy/src/reflections/vehicle_wet.rs`.

use super::*;

#[test]
fn tyre_textures_are_recognised_by_their_words() {
    for name in [
        "Reifen_vorn.bmp",
        "TYRE01.dds",
        "tire_rear.bmp",
        "rubber.tga",
    ] {
        assert!(is_tyre_texture(name), "{name} is a tyre");
    }
    for name in ["Bus_Body.bmp", "entire_front.bmp", "glass.bmp", ""] {
        assert!(!is_tyre_texture(name), "{name} is not a tyre");
    }
}

#[test]
fn a_tyre_takes_its_share_of_the_wetness_whatever_the_flag() {
    assert_eq!(part_wetness(true, false, 0.0), 0.0);
    assert_eq!(part_wetness(true, false, 1.0), TYRE_WET_SHARE);
    assert_eq!(part_wetness(true, true, 1.0), TYRE_WET_SHARE);
    assert_eq!(part_wetness(true, false, 4.0), TYRE_WET_SHARE);
}

#[test]
fn paint_takes_the_moisture_rule_and_stays_dry_without_the_flag() {
    assert_eq!(part_wetness(false, true, 0.7), 0.7);
    assert_eq!(part_wetness(false, true, 3.0), 1.0);
    assert_eq!(part_wetness(false, false, 1.0), 0.0);
}
