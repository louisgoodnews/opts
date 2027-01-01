//! Unit tests of `opts-audio-curves/src/portal.rs`.

use super::*;

#[test]
fn clamps_bounds_and_interpolates_openness() {
    let clamped = PortalReading::new(100.0, 5.0);
    assert_eq!(clamped.cutoff_hz, PORTAL_MIN_CUTOFF_HZ);
    assert_eq!(clamped.gain_db, PORTAL_MAX_GAIN_DB);

    assert_eq!(PortalReading::interpolate(0.0), PortalReading::closed());
    assert_eq!(PortalReading::interpolate(1.0), PortalReading::open());
    let mid = PortalReading::interpolate(0.5);
    assert!((mid.cutoff_hz - 9_450.0).abs() < 1e-3);
    assert!((mid.gain_db + 5.0).abs() < 1e-3);
    assert!(mid.linear_gain() < 1.0 && mid.linear_gain() > PortalReading::closed().linear_gain());
}
