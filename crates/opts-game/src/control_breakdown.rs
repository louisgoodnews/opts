//! Control protocol of the electrics breakdown (M-0157): `vehicle.breakdown` answers the state of
//! the player's electrics fault. With `repair: true` it repairs a standing fault. A repair is
//! refused while the vehicle moves faster than the stopped rule (the refuel rule). The repair is
//! not yet tied to a depot (M-0158); the flag is cleared by the bridge on the next step.

use bevy::prelude::*;
use opts_bevy::control::state::{ControlRegistry, Outcome};
use opts_bevy::vehicle_script::{BreakdownSetting, VehicleScripts};
use opts_bevy::{PlayerVehicle, VehicleController};
use opts_cli::protocol::{code, RpcError};
use opts_sim::vehicle::breakdown::{BreakdownMode, ElectricsFault, STOPPED_BELOW_M_S};
use serde_json::{json, Value};

/// Registers `vehicle.breakdown`.
pub fn register(registry: &mut ControlRegistry) {
    registry.register("vehicle.breakdown", breakdown);
}

/// The answer: the mode, whether the electrics are down, the flag and the distance to the next
/// fault (metres, 0 while the fault stands).
#[must_use]
pub fn describe(mode: BreakdownMode, fault: &ElectricsFault) -> Value {
    json!({
        "mode": mode.key(),
        "failed": fault.is_failed(),
        "flag": fault.flag(),
        "distance_left_m": fault.distance_left_m(),
    })
}

/// Applies a `repair` request and answers. With `repair: true` the answer gains `refused`: a
/// standing fault is not repaired while the vehicle moves.
#[must_use]
pub fn apply(
    mode: BreakdownMode,
    fault: &mut ElectricsFault,
    moving: bool,
    params: &Value,
) -> Value {
    let requested = params.get("repair").and_then(Value::as_bool) == Some(true);
    let mut refused = false;
    if requested && fault.is_failed() {
        if moving {
            refused = true;
        } else {
            fault.repair();
        }
    }
    let mut answer = describe(mode, fault);
    if let Some(map) = answer.as_object_mut() {
        if requested {
            map.insert("refused".into(), json!(refused));
        }
    }
    answer
}

fn breakdown(world: &mut World, params: &Value) -> Outcome {
    let mode = world
        .get_resource::<BreakdownSetting>()
        .map_or(BreakdownMode::Off, |s| s.0);
    let mut q =
        world.query_filtered::<(&VehicleController, &mut VehicleScripts), With<PlayerVehicle>>();
    let Some((controller, mut scripts)) = q.iter_mut(world).next() else {
        return Outcome::err(RpcError::new(
            code::NOT_READY,
            "there is no player vehicle (start a drive first)",
        ));
    };
    let moving = controller.sim.chassis.forward_speed_m_s().abs() >= STOPPED_BELOW_M_S;
    Outcome::ok(apply(mode, &mut scripts.electrics, moving, params))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn failed() -> ElectricsFault {
        let mut fault = ElectricsFault::new(1);
        fault.advance(f32::MAX);
        fault
    }

    #[test]
    fn a_standing_fault_shows_in_the_state() {
        let fault = failed();
        let answer = describe(BreakdownMode::On, &fault);
        assert_eq!(answer["failed"], json!(true));
        assert_eq!(answer["flag"], json!(1.0));
        assert_eq!(answer["mode"], json!("on"));
    }

    #[test]
    fn a_stopped_repair_clears_the_fault() {
        let mut fault = failed();
        let answer = apply(
            BreakdownMode::On,
            &mut fault,
            false,
            &json!({"repair": true}),
        );
        assert_eq!(answer["failed"], json!(false), "repair clears the failure");
        assert_eq!(answer["flag"], json!(0.0));
        assert_eq!(answer["refused"], json!(false));
    }

    #[test]
    fn a_repair_while_moving_is_refused_and_the_fault_stands() {
        let mut fault = failed();
        let answer = apply(
            BreakdownMode::On,
            &mut fault,
            true,
            &json!({"repair": true}),
        );
        assert_eq!(answer["refused"], json!(true));
        assert!(fault.is_failed());
    }

    #[test]
    fn a_plain_read_changes_nothing() {
        let mut fault = failed();
        let answer = apply(BreakdownMode::On, &mut fault, false, &json!({}));
        assert!(answer.get("refused").is_none());
        assert!(fault.is_failed());
    }
}
