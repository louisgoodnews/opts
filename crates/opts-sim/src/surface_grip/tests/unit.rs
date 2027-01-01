//! Unit tests of `opts-sim/src/surface_grip.rs`.

use super::*;

#[test]
fn dry_surface_keeps_the_vehicle_friction() {
    assert_eq!(coefficient(0.0, 0.0, 0.0), ROAD_FRICTION);
}

#[test]
fn full_wetness_snow_and_ice_give_their_coefficients() {
    assert!((coefficient(1.0, 0.0, 0.0) - MU_WET).abs() < 1e-6);
    assert!((coefficient(1.0, 1.0, 0.0) - MU_SNOW).abs() < 1e-6);
    assert!((coefficient(1.0, 1.0, 1.0) - MU_ICE).abs() < 1e-6);
}

#[test]
fn inputs_are_clamped_and_blend_monotonically() {
    assert_eq!(coefficient(5.0, 0.0, 0.0), coefficient(1.0, 0.0, 0.0));
    assert_eq!(coefficient(-1.0, 0.0, 0.0), MU_DRY);
    let half = coefficient(0.5, 0.0, 0.0);
    assert!(half < MU_DRY && half > MU_WET);
    assert!(coefficient(1.0, 0.5, 0.0) < MU_WET);
}

#[test]
fn approach_is_rate_limited_and_reaches_the_target() {
    let dt = 1.0 / 64.0;
    let next = approach(MU_DRY, MU_SNOW, dt);
    assert!((MU_DRY - next) <= MAX_RATE_PER_S * dt + 1e-6);
    let mut mu = MU_DRY;
    for _ in 0..(2.0 / dt) as usize {
        mu = approach(mu, MU_SNOW, dt);
    }
    assert!((mu - MU_SNOW).abs() < 1e-6, "{mu} after 2 s");
    assert_eq!(approach(MU_SNOW, MU_SNOW, dt), MU_SNOW);
}
