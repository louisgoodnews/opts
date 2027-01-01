//! Unit tests of `opts-audio-curves/src/ai_fx.rs`.

use super::*;

#[test]
fn brake_squeal_only_sounds_while_stopping() {
    assert_eq!(brake_squeal_gain(0.0, 1.0), 0.0);
    assert_eq!(brake_squeal_gain(2.5, 0.05), 0.0);
    assert_eq!(brake_squeal_gain(12.0, 1.0), 0.0);
    let peak = brake_squeal_gain(2.5, 0.8);
    assert!((peak - 0.8).abs() < 1e-5, "got {peak}");
    let taper = brake_squeal_gain(6.0, 0.8);
    assert!(taper > 0.0 && taper < peak);
}

#[test]
fn retarder_applies_to_heavy_vehicles_above_dropout_speed() {
    assert_eq!(retarder_gain(15.0, 0.8, false), 0.0);
    assert_eq!(retarder_gain(3.0, 0.8, true), 0.0);
    assert_eq!(retarder_gain(15.0, 0.0, true), 0.0);
    let mid = retarder_gain(11.0, 0.5, true);
    let high = retarder_gain(20.0, 0.5, true);
    assert!(mid > 0.0 && high > mid);
    assert!((retarder_pitch(4.0) - 0.7).abs() < 1e-5);
    assert!((retarder_pitch(25.0) - 1.8).abs() < 1e-5);
}

#[test]
fn viewpoint_filter_scopes_interior_and_exterior_sounds() {
    assert!(viewpoint_allows(None, true) && viewpoint_allows(None, false));
    assert!(viewpoint_allows(Some(0), true) && viewpoint_allows(Some(0), false));
    // 2 and 6 are interior sounds; 1 and 5 are exterior sounds (corpus-verified).
    assert!(viewpoint_allows(Some(2), true) && !viewpoint_allows(Some(2), false));
    assert!(viewpoint_allows(Some(6), true) && !viewpoint_allows(Some(6), false));
    assert!(!viewpoint_allows(Some(1), true) && viewpoint_allows(Some(1), false));
    assert!(!viewpoint_allows(Some(5), true) && viewpoint_allows(Some(5), false));
    assert!(viewpoint_allows(Some(99), true) && viewpoint_allows(Some(99), false));
}
