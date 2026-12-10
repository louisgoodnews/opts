//! Shared setup of the braking margin tests (M-0124 criterion 3): the bus, the expected mass and
//! the brake command. Used by `passenger_mass_braking.rs` and `passenger_mass_braking_pins.rs`.
use opts_sim::vehicle::dynamic_mass_kg;
use opts_sim::vehicle::inputs::GearPosition;
use opts_sim::VehicleSimulation;

pub const DT: f32 = 1.0 / 64.0;
pub const CURB_KG: f32 = 11_000.0;
/// Average passenger mass (kg): the setting's default.
pub const AVERAGE_KG: f32 = 75.0;
/// People in the loaded bus (the rated capacity is not in the files, see the card's audit).
pub const LOADED_PEOPLE: usize = 80;
pub const G: f32 = 9.81;

pub fn bus(people: usize) -> VehicleSimulation {
    let mut sim = VehicleSimulation::new_standard_bus(CURB_KG, 5.85);
    sim.passenger_mass_kg = dynamic_mass_kg(0.0, people, AVERAGE_KG);
    sim
}

// Mass the bus must move, from the parameters only (not from the sim).

pub fn expected_mass(people: usize) -> f32 {
    dynamic_mass_kg(CURB_KG, people, AVERAGE_KG)
}

pub fn brake_from(sim: &mut VehicleSimulation, kmh: f32) {
    sim.inputs.set_gear(GearPosition::Drive);
    sim.inputs.set_parking_brake(false);
    sim.chassis.local_velocity.y = kmh / 3.6;
    sim.inputs.set_throttle(0.0);
    sim.inputs.set_service_brake(1.0);
}

pub fn decel_from(sim: &mut VehicleSimulation, kmh: f32) -> (f32, Vec<f32>, f32, f32) {
    brake_from(sim, kmh);
    let mut samples = Vec::new();
    for step in 0..(2.4 / DT) as usize {
        sim.step(DT);
        let t = (step + 1) as f32 * DT;
        if t >= 2.0 {
            let body = sim.body.as_ref().unwrap();
            let loads: Vec<f32> = (0..sim.axles.len()).map(|i| body.axle_load_n(i)).collect();
            samples.push((t, sim.chassis.forward_speed_m_s(), loads));
        }
    }
    let (t0, v0, l0) = samples[0].clone();
    let (t1, v1, l1) = samples.last().unwrap().clone();
    let loads = l0.iter().zip(&l1).map(|(a, b)| 0.5 * (a + b)).collect();
    (t1 - t0, loads, v0, v1)
}
