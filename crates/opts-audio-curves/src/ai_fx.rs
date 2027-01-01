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
#[path = "ai_fx/tests/unit.rs"]
mod tests;
