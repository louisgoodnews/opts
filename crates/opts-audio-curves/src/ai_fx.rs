//! Pure gain and pitch curves for AI vehicle brake squeal and retarder sounds (`M-0140`).
//!
//! Designed to be evaluated per vehicle without audio-thread allocations or Bevy dependencies.

/// Gain (`0.0..=1.0`) for low-speed brake squeal while stopping.
///
/// Active only when braking above `0.1` and moving between `0.1 m/s` and `8.0 m/s` (~29 km/h),
/// peaking smoothly around `1.5..=4.0 m/s`.
#[must_use]
pub fn brake_squeal_gain(speed_mps: f32, brake_01: f32) -> f32 {
    let brake = brake_01.clamp(0.0, 1.0);
    if brake <= 0.1 || speed_mps <= 0.1 || speed_mps >= 8.0 {
        return 0.0;
    }
    let rise = ((speed_mps - 0.1) / 1.4).clamp(0.0, 1.0);
    let fall = ((8.0 - speed_mps) / 4.0).clamp(0.0, 1.0);
    let envelope = rise.min(fall);
    (envelope * brake).clamp(0.0, 1.0)
}

/// Gain (`0.0..=1.0`) for hydraulic/electric retarder whine on heavy vehicles (buses/trucks).
///
/// Returns `0.0` for light cars (`!is_heavy`), when braking is minimal (`<= 0.05`), or below
/// `4.0 m/s` (~14 km/h) where retarders drop out.
#[must_use]
pub fn retarder_gain(speed_mps: f32, brake_01: f32, is_heavy: bool) -> f32 {
    let brake = brake_01.clamp(0.0, 1.0);
    if !is_heavy || brake <= 0.05 || speed_mps <= 4.0 {
        return 0.0;
    }
    let speed_factor = ((speed_mps - 4.0) / 14.0).clamp(0.0, 1.0);
    (speed_factor * brake).clamp(0.0, 1.0)
}

/// Playback speed / pitch factor (`0.7..=1.8`) for a heavy vehicle's retarder whine.
#[must_use]
pub fn retarder_pitch(speed_mps: f32) -> f32 {
    let t = ((speed_mps - 4.0) / 21.0).clamp(0.0, 1.0);
    0.7 + 1.1 * t
}

/// Whether an OMSI `[viewpoint]` sound filter is audible from the current camera (`M-0139`).
///
/// Matches the corpus-verified rule in `opts-game::sound_logic::viewpoint`: interior sounds are
/// `2` and `6`, exterior sounds are `1` and `5`, and every other value (including `None` and `0`)
/// plays everywhere.
#[must_use]
pub fn viewpoint_allows(viewpoint: Option<i32>, in_interior: bool) -> bool {
    match viewpoint {
        Some(2 | 6) => in_interior,
        Some(1 | 5) => !in_interior,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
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
}
