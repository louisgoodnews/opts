//! The `fuel` section (M-0123): the fuel or battery charge of each session vehicle. A file
//! without it keeps the vehicles' fresh models (the player's fuel share at the start).

use bevy::prelude::*;
use opts_bevy::VehicleController;
use opts_sim::vehicle::fuel::FuelState;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{parse, to_value};
use crate::session_vehicles::{SessionVehicles, VehicleId};

/// Data of the `fuel` section.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FuelData {
    /// The charge of each session vehicle that has a model.
    pub vehicles: Vec<VehicleFuel>,
}

/// The charge of one session vehicle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VehicleFuel {
    /// The session vehicle.
    pub id: VehicleId,
    /// Its fuel model as saved (the consumption mode in it is the one of the saving session).
    pub fuel: FuelState,
}

/// The model a restored charge takes: the saved content and kind, the consumption mode of the
/// live model (the setting decides it, not the file).
#[must_use]
pub fn restored(saved: FuelState, live: Option<&FuelState>) -> FuelState {
    let mut fuel = saved;
    if let Some(live) = live {
        fuel.mode = live.mode;
    }
    fuel
}

pub(super) fn fuel_capture(world: &mut World) -> Result<Option<Value>, String> {
    let reg = world.resource::<SessionVehicles>();
    let vehicles = reg
        .records()
        .iter()
        .filter(|r| r.is_alive())
        .filter_map(|r| {
            let entity = r.entity?;
            let fuel = world.get::<VehicleController>(entity)?.sim.fuel.clone()?;
            Some(VehicleFuel { id: r.id, fuel })
        })
        .collect();
    to_value(&FuelData { vehicles })
}

pub(super) fn fuel_apply(world: &mut World, data: &Value) -> Result<(), String> {
    let saved: FuelData = parse(data, "fuel")?;
    for v in saved.vehicles {
        let entity = world
            .resource::<SessionVehicles>()
            .get(v.id)
            .filter(|r| r.is_alive())
            .and_then(|r| r.entity);
        let Some(entity) = entity else { continue };
        let Some(mut controller) = world.get_mut::<VehicleController>(entity) else {
            continue;
        };
        let fuel = restored(v.fuel, controller.sim.fuel.as_ref());
        controller.sim.fuel = Some(fuel);
    }
    Ok(())
}

#[cfg(test)]
#[path = "fuel/tests/unit.rs"]
mod tests;
