//! Unit tests of `opts-audio-curves/src/acoustic.rs`.

use super::*;

#[test]
fn door_portal_opens_cutoff_and_gain_above_sealed_room() {
    let dist = Distance::new(5.0, 100.0);
    let saloon = RoomAcoustics::new("saloon", 900.0, -10.0);
    let door = PortalCurve::standard("door_1.open");

    let sealed = evaluate_source(dist, 5.0, &saloon, None);
    let half = evaluate_source(dist, 5.0, &saloon, Some((&door, 0.5)));
    let open = evaluate_source(dist, 5.0, &saloon, Some((&door, 1.0)));

    assert!((sealed.cutoff_hz - 900.0).abs() < 1e-3);
    assert!(half.cutoff_hz > sealed.cutoff_hz && half.cutoff_hz < open.cutoff_hz);
    assert!((open.cutoff_hz - 18_000.0).abs() < 1e-3);
    assert!((open.gain - 1.0).abs() < 1e-5);
    assert!(sealed.gain < half.gain && half.gain < open.gain);
}

#[test]
fn exterior_room_passes_distance_gain_unchanged() {
    let dist = Distance::new(5.0, 100.0);
    let ext = RoomAcoustics::exterior();
    let frame = evaluate_source(dist, 10.0, &ext, None);
    assert!((frame.gain - dist.gain(10.0)).abs() < 1e-6);
    assert!((frame.cutoff_hz - PORTAL_MAX_CUTOFF_HZ).abs() < 1e-3);
}
