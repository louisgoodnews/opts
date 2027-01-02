//! Power balance of the DC link: drive, auxiliaries, generator and battery.

use crate::limits::ActiveLimit;
use crate::operating::{DrivePower, Operating};
use crate::PowerWindow;

/// What the DC link has to serve in this step (W).
#[derive(Debug, Clone, Copy)]
pub(super) struct Link {
    pub window: PowerWindow,
    pub auxiliary: f64,
    pub generator: f64,
}

impl Link {
    /// Generator power that is accepted while the drive takes `drive`: no more than drive, auxiliaries and the
    /// battery can take.
    fn accepted(&self, drive: f64) -> f64 {
        self.generator
            .min(drive + self.auxiliary - self.window.min)
            .max(0.0)
    }

    /// Power beside the drive while it takes `drive`: auxiliaries minus the accepted generator power.
    pub fn load(&self, drive: f64) -> f64 {
        self.auxiliary - self.accepted(drive)
    }
}

/// The settled step: signed torque and every power.
#[derive(Debug, Clone, Copy)]
pub(super) struct Flow {
    pub torque: f64,
    pub power: DrivePower,
    pub auxiliary: f64,
    pub generator: f64,
    pub battery_power: f64,
    pub limit: ActiveLimit,
}

/// Balances the link at the applied `torque`. What the battery cannot supply is taken from the auxiliaries; if that
/// is not enough, the inverter blocks.
pub(super) fn settle(
    point: &Operating,
    torque: f64,
    speed: f64,
    link: &Link,
    limit: ActiveLimit,
) -> Flow {
    if point.controllable() {
        let power = point.power(torque.abs(), torque * speed < 0.0);
        if let Some(flow) = balance(torque, power, link, limit) {
            return flow;
        }
    }
    let (drag, power) = point.blocked();
    let torque = if speed > 0.0 { -drag } else { drag };
    // A blocked drive takes no power, so this balance always exists.
    balance(torque, power, link, ActiveLimit::Blocked).unwrap_or(Flow {
        torque,
        power,
        auxiliary: 0.0,
        generator: 0.0,
        battery_power: 0.0,
        limit: ActiveLimit::Blocked,
    })
}

/// The balance at one drive power, or `None` when even without auxiliaries the battery cannot supply it.
fn balance(torque: f64, power: DrivePower, link: &Link, limit: ActiveLimit) -> Option<Flow> {
    let drive = power.total();
    let generator = link.accepted(drive);
    let missing = (drive + link.auxiliary - generator - link.window.max).max(0.0);
    if missing > link.auxiliary {
        return None;
    }
    let auxiliary = link.auxiliary - missing;
    Some(Flow {
        torque,
        power,
        auxiliary,
        generator,
        battery_power: drive + auxiliary - generator,
        limit,
    })
}
