//! The charge in the fuel model, the consumption modes and saves.

use opts_sim_powertrain::first_bus;

use super::tests::{electric_bus, run, DT};
use crate::vehicle::fuel::{FuelKind, FuelMode, FuelState};
use crate::vehicle::VehicleSimulation;

#[test]
fn the_mode_off_keeps_the_charge_and_accelerated_drains_faster() {
    let used = |mode| {
        let mut sim = electric_bus(0.6);
        sim.fuel.as_mut().unwrap().mode = mode;
        sim.inputs.set_throttle(1.0);
        run(&mut sim, 5.0);
        0.6 - sim.fuel_level().unwrap()
    };
    let (off, realistic, fast) = (
        used(FuelMode::Off),
        used(FuelMode::Realistic),
        used(FuelMode::Accelerated),
    );
    assert!(off.abs() < 1e-6, "{off}");
    assert!((fast / realistic - 10.0).abs() < 0.5, "{realistic} {fast}");
}

#[test]
fn a_saved_drive_continues_with_the_same_bits() {
    let mut a = electric_bus(0.5);
    a.inputs.set_throttle(0.8);
    run(&mut a, 6.0);
    let mut b: VehicleSimulation = bincode::deserialize(&bincode::serialize(&a).unwrap()).unwrap();
    assert_eq!(a, b);
    for sim in [&mut a, &mut b] {
        sim.inputs.set_throttle(0.0);
        sim.inputs.set_service_brake(0.3);
        run(sim, 2.0);
    }
    assert_eq!(a, b);
    let charge = |s: &VehicleSimulation| s.electric.as_ref().unwrap().state().charge.to_bits();
    assert_eq!(charge(&a), charge(&b));
}

#[test]
fn the_charge_comes_back_through_the_saved_fuel_model() {
    let mut old = electric_bus(0.7);
    old.inputs.set_throttle(1.0);
    run(&mut old, 10.0);
    let text = serde_json::to_string(old.fuel.as_ref().unwrap()).unwrap();
    let mut new = electric_bus(1.0);
    new.fuel = Some(serde_json::from_str::<FuelState>(&text).unwrap());
    new.step(DT);
    let level = |s: &VehicleSimulation| s.electric.as_ref().unwrap().level();
    assert!((level(&new) - level(&old)).abs() < 1e-5);
    assert!(level(&new) < 0.7);
}

#[test]
fn a_save_from_before_the_drive_loads_without_it_and_bad_data_is_refused() {
    let mut old = serde_json::to_value(VehicleSimulation::default()).unwrap();
    old.as_object_mut().unwrap().remove("electric");
    let loaded: VehicleSimulation = serde_json::from_value(old).unwrap();
    assert!(loaded.electric.is_none());

    let mut bad = serde_json::to_value(electric_bus(0.5)).unwrap();
    bad["electric"]["spec"]["motor"]["resistance"] = 0.0.into();
    assert!(serde_json::from_value::<VehicleSimulation>(bad).is_err());

    let mut spec = first_bus();
    spec.gear.ratio = -1.0;
    let mut sim = VehicleSimulation::default();
    assert!(sim.fit_electric_drive(spec, 0.5, 0.0).is_err());
    assert!(sim.electric.is_none() && sim.fuel.is_none());
}

#[test]
fn the_fuel_model_shows_the_usable_charge() {
    let sim = electric_bus(0.25);
    let fuel = sim.fuel.as_ref().unwrap();
    assert_eq!(fuel.kind, FuelKind::Electric);
    assert!((fuel.level() - 0.25).abs() < 1e-6);
    assert!((fuel.capacity - 42.5).abs() < 1e-3, "50 Ah, 0.10 to 0.95");
}
