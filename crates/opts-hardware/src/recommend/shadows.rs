//! Recommended shadow quality (`graphics.shadows`): the preset that suits the graphics adapter.

use super::*;

/// Stored value of `graphics.shadows` for this machine: `off` (software rendering), `low`,
/// `medium` or `high`, by the GPU tier. Unknown adapters get `medium`.
#[must_use]
pub fn recommended_shadow_quality(p: &HardwareProfile) -> &'static str {
    if is_software(p) {
        return "off";
    }
    match gpu_tier(p) {
        GpuTier::Low => "low",
        GpuTier::Unknown | GpuTier::Mid => "medium",
        GpuTier::High => "high",
    }
}
