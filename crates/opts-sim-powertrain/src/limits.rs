//! Largest torque the battery allows, found by searches with a fixed number of steps.
//!
//! The electrical power is a convex function of the torque. While driving it rises from zero torque on. While
//! braking it first falls to a minimum and then rises again, because the copper loss grows with the square of the
//! torque.

use serde::{Deserialize, Serialize};

use crate::PowerWindow;

/// Steps of each search; the interval shrinks below the resolution that matters.
const SEARCH_STEPS: u32 = 64;

/// What kept the torque below the demand in the last step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ActiveLimit {
    /// Nothing: the torque follows the demand.
    #[default]
    None,
    /// The inverter runs at its current limit.
    InverterCurrent,
    /// The battery voltage is too low for more torque at this speed (field weakening).
    InverterVoltage,
    /// Brake torque near standstill: the fade, or the point from which more torque returns less energy.
    Regeneration,
    /// Regeneration is locked by the host (ABS).
    RegenerationLocked,
    /// The battery cannot take more power.
    BatteryCharge,
    /// The battery cannot give more power.
    BatteryDischarge,
    /// The inverter is blocked: the battery cannot supply the losses, or the speed is too high for its voltage.
    Blocked,
}

/// A torque (Nm, as a size) and what limited it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Limited {
    pub torque: f64,
    pub limit: ActiveLimit,
}

/// The torque in `0..=cap` with the lowest power.
fn lowest_power(power: &impl Fn(f64) -> f64, cap: f64) -> f64 {
    let (mut low, mut high) = (0.0, cap);
    for _ in 0..SEARCH_STEPS {
        let third = (high - low) / 3.0;
        if power(low + third) > power(high - third) {
            low += third;
        } else {
            high -= third;
        }
    }
    // The search approaches an end of the range without reaching it.
    if high > cap * (1.0 - 1e-6) {
        cap
    } else {
        low
    }
}

/// Bisection between `good`, which passes `test`, and `bad`, which does not. The result always passes.
fn bisect(mut good: f64, mut bad: f64, test: impl Fn(f64) -> bool) -> f64 {
    for _ in 0..SEARCH_STEPS {
        let middle = 0.5 * (good + bad);
        if test(middle) {
            good = middle;
        } else {
            bad = middle;
        }
    }
    good
}

/// The largest useful brake torque up to `cap`: it stops at the lowest power and at the charging limit.
pub(crate) fn most_braking(power: impl Fn(f64) -> f64, cap: f64, window: PowerWindow) -> Limited {
    let lowest = lowest_power(&power, cap);
    if power(lowest) < window.min {
        return Limited {
            torque: bisect(0.0, lowest, |t| power(t) >= window.min),
            limit: ActiveLimit::BatteryCharge,
        };
    }
    let limit = if lowest < cap {
        ActiveLimit::Regeneration
    } else {
        ActiveLimit::None
    };
    Limited {
        torque: lowest,
        limit,
    }
}

/// Reduces a torque that the driver asked for (not braking) until the battery can supply or take its power.
/// `opposing` is true when it acts against the motion, for example while it catches a roll-back.
pub(crate) fn allowed(
    power: impl Fn(f64) -> f64,
    wanted: f64,
    opposing: bool,
    window: PowerWindow,
) -> Limited {
    let lowest = if opposing {
        lowest_power(&power, wanted)
    } else {
        0.0
    };
    if opposing && power(lowest) < window.min {
        return Limited {
            torque: bisect(0.0, lowest, |t| power(t) >= window.min),
            limit: ActiveLimit::BatteryCharge,
        };
    }
    if power(wanted) <= window.max {
        return Limited {
            torque: wanted,
            limit: ActiveLimit::None,
        };
    }
    let torque = if power(lowest) > window.max {
        lowest
    } else {
        bisect(lowest, wanted, |t| power(t) <= window.max)
    };
    Limited {
        torque,
        limit: ActiveLimit::BatteryDischarge,
    }
}

#[cfg(test)]
#[path = "limits/tests/unit.rs"]
mod tests;
