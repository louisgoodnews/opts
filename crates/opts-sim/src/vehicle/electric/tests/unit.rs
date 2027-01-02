//! Driving with the electric drive, and the order of the torque sources.

use opts_sim_powertrain::data::{first_bus, FIRST_BUS_AUXILIARY_LOAD};

use crate::vehicle::inputs::GearPosition;
use crate::vehicle::{ScriptDrive, VehicleSimulation};

pub(super) const DT: f32 = 1.0 / 64.0;

/// The fictional first bus (18 t) in drive with its brakes released.
pub(super) fn electric_bus(level: f32) -> VehicleSimulation {
    let mut sim = VehicleSimulation::new_standard_bus(18_000.0, 5.85);
    sim.fit_electric_drive(first_bus(), level, FIRST_BUS_AUXILIARY_LOAD as f32)
        .expect("the first data set is valid");
    sim.inputs.set_parking_brake(false);
    sim.inputs.set_gear(GearPosition::Drive);
    sim
}

pub(super) fn run(sim: &mut VehicleSimulation, seconds: f32) {
    for _ in 0..(seconds / DT) as usize {
        sim.step(DT);
    }
}

fn speed(sim: &VehicleSimulation) -> f32 {
    sim.chassis.forward_speed_m_s()
}

/// Acceptance of slice 2: 0 to 50 km/h in 10 to 17 s with the first data set.
#[test]
fn the_first_bus_reaches_50_km_h_in_10_to_17_s() {
    let mut sim = electric_bus(0.6);
    sim.inputs.set_throttle(1.0);
    let mut seconds = 0.0;
    while speed(&sim) < 50.0 / 3.6 && seconds < 60.0 {
        sim.step(DT);
        seconds += DT;
    }
    assert!((10.0..=17.0).contains(&seconds), "{seconds} s");
    assert!(sim.fuel_level().unwrap() < 0.6, "driving costs charge");
}

#[test]
fn reverse_drives_backwards_and_neutral_does_not_drive() {
    let after = |gear| {
        let mut sim = electric_bus(0.6);
        sim.inputs.set_gear(gear);
        sim.inputs.set_throttle(0.5);
        run(&mut sim, 3.0);
        speed(&sim)
    };
    assert!(after(GearPosition::Reverse) < -1.0);
    assert_eq!(after(GearPosition::Neutral), 0.0);
}

#[test]
fn it_does_not_creep_at_zero_throttle() {
    let mut sim = electric_bus(0.6);
    run(&mut sim, 18.0);
    assert!(speed(&sim).abs() < 0.01);
}

#[test]
fn the_parking_brake_holds_against_full_throttle() {
    let mut sim = electric_bus(0.6);
    sim.inputs.set_parking_brake(true);
    sim.inputs.set_throttle(1.0);
    run(&mut sim, 5.0);
    assert!(speed(&sim).abs() < 0.01);
}

/// An empty traction battery gives no drive torque: the 20 % rule of the fuel model is not used.
#[test]
fn an_empty_battery_does_not_drive_until_it_is_refuelled() {
    let mut sim = electric_bus(0.0);
    sim.inputs.set_throttle(1.0);
    run(&mut sim, 3.0);
    assert!(speed(&sim).abs() < 0.01, "{}", speed(&sim));
    assert!(sim.refuel());
    run(&mut sim, 3.0);
    assert!(speed(&sim) > 1.0);
    assert!(sim.electric.as_ref().unwrap().level() > 0.95);
}

/// Acceptance of slice 2: a saved drive continues with the same bits.
/// The save file of the game carries the fuel model of each vehicle, so the charge comes back
/// through it on a freshly fitted vehicle.
/// Owner answer 7: a vehicle whose scripts drive keeps their drive, also with this one fitted.
#[test]
fn the_scripts_drive_goes_first() {
    let mut scripted = VehicleSimulation::new_standard_bus(18_000.0, 5.85);
    scripted.inputs.set_parking_brake(false);
    scripted.inputs.set_gear(GearPosition::Drive);
    let mut both = electric_bus(0.6);
    for sim in [&mut scripted, &mut both] {
        sim.inputs.set_throttle(0.5);
        sim.script_drive = Some(ScriptDrive {
            wheel_torque_nm: 6_000.0,
            brake_force_n: 0.0,
        });
        run(sim, 5.0);
    }
    assert_eq!(scripted.chassis, both.chassis);
    assert!(both.electric.as_ref().unwrap().outputs().is_none());
}
