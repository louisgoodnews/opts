//! The electrics breakdown bridge (M-0157): while the setting `vehicle.breakdowns` is on, the
//! player's vehicle counts the distance it drives and sets the fault flag `elec_failure_general`
//! when its electrics fail. The stock electrics script keeps the main busbar off while the flag
//! is set. The repair (`vehicle.breakdown`, `control_breakdown.rs` in `opts-game`) clears the
//! fault; the flag is cleared here on the next step.
//!
//! The flag is written only when it changes, so a flag the scripts set themselves (a collision)
//! is left alone. With the setting off nothing is written, unless a fault stood, which is cleared.

use super::*;
use opts_sim::vehicle::breakdown::{BreakdownMode, ElectricsFault, ELECTRICS_FLAG_VAR};

/// Seed of the electrics fault generator: fixed, so a replay of the same drive fails at the same
/// metre.
pub const FAULT_SEED: u64 = 0x0157_0B0E;

/// The setting's mode as the systems see it. `Off` by default.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BreakdownSetting(pub BreakdownMode);

/// The fault flag's variable of an engine whose scripts drive the main busbar (the electrics);
/// `None` for a vehicle without electrics scripts.
pub fn electrics_flag_of(engine: &mut ScriptEngine) -> Option<u32> {
    if !engine.writes("elec_busbar_main") {
        return None;
    }
    Some(engine.variable_id(ELECTRICS_FLAG_VAR))
}

/// One step of the electrics breakdown of a vehicle: with the mode on, `distance_m` counts towards
/// the next fault, and a fault that comes sets the flag; with the mode off a standing fault is
/// repaired. The flag is cleared once the fault is gone.
pub fn step_electrics(
    engine: &mut ScriptEngine,
    var: u32,
    fault: &mut ElectricsFault,
    flagged: &mut bool,
    mode: BreakdownMode,
    distance_m: f32,
) {
    if mode.is_on() {
        if fault.advance(distance_m) {
            engine.set_id(var, 1.0);
            *flagged = true;
        }
    } else if fault.is_failed() {
        fault.repair();
    }
    if *flagged && !fault.is_failed() {
        engine.set_id(var, 0.0);
        *flagged = false;
    }
}

/// Fixed-step system: the player's vehicle counts the distance it drives and takes its electrics
/// fault after the scripts ran. Other vehicles never fail.
pub fn electrics_breakdown_system(
    time: Res<Time>,
    setting: Res<BreakdownSetting>,
    mut query: Query<(&mut VehicleController, &mut VehicleScripts), With<PlayerVehicle>>,
) {
    let dt = time.delta_secs().max(0.0);
    for (controller, mut scripts) in &mut query {
        let speed = controller.sim.chassis.forward_speed_m_s().abs();
        let VehicleScripts {
            engine,
            electrics_flag,
            electrics,
            electrics_flagged,
            ..
        } = &mut *scripts;
        let Some(var) = *electrics_flag else {
            continue;
        };
        let Ok(engine) = engine.get_mut() else {
            continue;
        };
        step_electrics(
            engine,
            var,
            electrics,
            electrics_flagged,
            setting.0,
            speed * dt,
        );
    }
}

#[cfg(test)]
#[path = "breakdown/tests/unit.rs"]
mod tests;
