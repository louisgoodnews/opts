//! One fixed step of the electric drive.
//!
//! Order: torque limit from the speed and the last terminal voltage; lagged torque within it; reduction to what the
//! battery can supply or take; then current, voltage, charge and polarisation from the torque that is applied.

mod demand;
mod link;
mod types;

use crate::operating::Operating;
use crate::CheckedSpec;
use demand::{brake, braking_available, drive};
use link::{settle, Link};
pub use types::{DriveInputs, DriveOutputs, DriveState};

/// Advances `state` by `dt` seconds and returns what the drive did.
///
/// Inputs outside their range are clamped and values that are not finite count as 0; a `dt` that is not positive
/// changes neither charge nor polarisation.
#[must_use]
pub fn step(
    spec: &CheckedSpec,
    state: &mut DriveState,
    inputs: &DriveInputs,
    dt: f64,
) -> DriveOutputs {
    let spec = spec.get();
    let inputs = inputs.sanitised();
    let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
    let battery = &spec.battery;
    let open_circuit = battery.open_circuit_voltage(state.charge);
    let source = open_circuit - state.polarisation;
    let link = Link {
        window: battery.power_window(state.charge, source, inputs.mode, dt),
        auxiliary: inputs.auxiliary_load,
        generator: inputs.generator_power,
    };
    let point = Operating::new(spec, inputs.motor_speed, state.terminal_voltage);
    let available = braking_available(&point, &link, inputs.regeneration_allowed);

    let lag = dt / (spec.motor.torque_time + dt);
    let peak = spec.peak_torque();
    let (torque, limit) = if inputs.braking {
        brake(state.torque, &inputs, peak, lag, available)
    } else {
        drive(state.torque, &inputs, peak, lag, &point, &link)
    };
    let flow = settle(&point, torque, inputs.motor_speed, &link, limit);

    let current = battery.current(source, flow.battery_power);
    let polarisation = state.polarisation;
    let voltage = source - battery.series_resistance * current;
    let change = inputs.mode.factor() * current * dt / battery.capacity_as();
    state.charge = (state.charge - change).clamp(0.0, 1.0);
    state.polarisation += (current * battery.polarisation_resistance - polarisation) * dt
        / (battery.polarisation_time + dt);
    state.terminal_voltage = voltage;
    state.torque = flow.torque;

    let gear = spec.gear;
    // The gear loss lies on the side that receives the power.
    let gearing = if flow.power.mechanical < 0.0 {
        gear.ratio / gear.efficiency
    } else {
        gear.ratio * gear.efficiency
    };
    let wheel_torque = flow.torque * gearing;
    DriveOutputs {
        motor_torque: flow.torque,
        wheel_torque,
        regeneration_available: available.torque,
        battery_power: flow.battery_power,
        battery_current: current,
        battery_voltage: voltage,
        open_circuit_voltage: open_circuit,
        polarisation_voltage: polarisation,
        mechanical_power: flow.power.mechanical,
        recovered_power: (-flow.power.total()).max(0.0),
        copper_loss: flow.power.copper,
        iron_loss: flow.power.iron,
        inverter_loss: flow.power.inverter,
        gear_loss: flow.power.mechanical - wheel_torque * inputs.motor_speed / gear.ratio,
        battery_loss: battery.series_resistance * current * current,
        auxiliary_power: flow.auxiliary,
        generator_power: flow.generator,
        resistor_power: 0.0,
        limit: flow.limit,
    }
}

#[cfg(test)]
#[path = "step/tests/unit.rs"]
mod tests;

#[cfg(test)]
#[path = "step/tests/cycle.rs"]
mod cycle_tests;

#[cfg(test)]
#[path = "step/tests/limits.rs"]
mod limit_tests;
