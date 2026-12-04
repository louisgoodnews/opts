//! Tests of the ambient occlusion mode (M-0122): the text, and which anti-aliasing modes allow it.

use opts_ambient_occlusion::{ao_for, AoMode};
use opts_anti_alias::AaMode;

#[test]
fn the_texts_round_trip_and_unknown_texts_are_refused() {
    for mode in AoMode::ALL {
        assert_eq!(AoMode::parse(mode.name()), Some(mode));
    }
    assert_eq!(AoMode::parse("high"), None);
    assert_eq!(AoMode::parse(""), None);
}

#[test]
fn the_default_is_off() {
    assert_eq!(AoMode::default(), AoMode::Off);
}

#[test]
fn off_gives_no_occlusion_under_any_anti_aliasing() {
    for aa in AaMode::ALL {
        assert!(ao_for(AoMode::Off, aa).is_none(), "{aa:?}");
    }
}

#[test]
fn on_is_refused_under_msaa_so_the_picture_stays_today_s() {
    assert!(ao_for(AoMode::On, AaMode::Msaa4).is_none());
}

#[test]
fn on_is_granted_under_smaa_and_under_no_anti_aliasing() {
    assert!(ao_for(AoMode::On, AaMode::Smaa).is_some());
    assert!(ao_for(AoMode::On, AaMode::Off).is_some());
}
