//! From the demand of the host to the lagged torque within the limits.

use super::link::Link;
use super::DriveInputs;
use crate::limits::{allowed, most_braking, ActiveLimit, Limited};
use crate::operating::Operating;

/// -1, 0 or 1. Unlike `f64::signum`, zero has no direction.
fn direction(value: f64) -> f64 {
    if value == 0.0 {
        0.0
    } else {
        value.signum()
    }
}

/// The largest brake torque of the motor now.
pub(super) fn braking_available(
    point: &Operating,
    link: &Link,
    regeneration_allowed: bool,
) -> Limited {
    if !regeneration_allowed {
        return Limited {
            torque: 0.0,
            limit: ActiveLimit::RegenerationLocked,
        };
    }
    let cap = point.max_braking();
    let drive = |t: f64| point.power(t, true).total();
    let load = link.load(drive(0.0));
    let most = most_braking(|t| drive(t) + load, cap, link.window);
    if most.limit != ActiveLimit::None {
        return most;
    }
    // At the cap: below the fade speed the fade set it, above it the inverter.
    let limit = if cap < point.max_torque() || cap == 0.0 {
        ActiveLimit::Regeneration
    } else {
        ActiveLimit::InverterVoltage
    };
    Limited { torque: cap, limit }
}

/// Lagged brake torque (signed) against the motion, and its limit.
pub(super) fn brake(
    last: f64,
    inputs: &DriveInputs,
    peak: f64,
    lag: f64,
    available: Limited,
) -> (f64, ActiveLimit) {
    let against = -direction(inputs.motor_speed);
    let wanted = inputs.demand.abs() * peak;
    let last = (last * against).max(0.0);
    let torque = last + (wanted.min(available.torque) - last) * lag;
    let limit = if wanted > available.torque {
        available.limit
    } else if wanted >= peak {
        ActiveLimit::InverterCurrent
    } else {
        ActiveLimit::None
    };
    (torque.min(available.torque) * against, limit)
}

/// Lagged torque (signed) of a drive demand, and its limit.
pub(super) fn drive(
    last: f64,
    inputs: &DriveInputs,
    peak: f64,
    lag: f64,
    point: &Operating,
    link: &Link,
) -> (f64, ActiveLimit) {
    let cap = point.max_torque() * inputs.traction_share;
    let wanted = inputs.demand * inputs.traction_share * peak;
    let torque = (last + (wanted.clamp(-cap, cap) - last) * lag).clamp(-cap, cap);
    let opposing = torque * inputs.motor_speed < 0.0;
    let power = |t: f64| point.power(t, opposing).total();
    let size = torque.abs();
    let load = link.load(power(if opposing { 0.0 } else { size }));
    let result = allowed(|t| power(t) + load, size, opposing, link.window);
    let limit = if result.limit != ActiveLimit::None {
        result.limit
    } else if wanted.abs() > cap {
        ActiveLimit::InverterVoltage
    } else if wanted.abs() >= peak {
        ActiveLimit::InverterCurrent
    } else {
        ActiveLimit::None
    };
    (result.torque * direction(torque), limit)
}
