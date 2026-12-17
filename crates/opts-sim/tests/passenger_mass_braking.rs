//! Braking margin of the dynamic mass (M-0124 criterion 3): the 50 km/h stop of the empty and the
//! loaded bus, checked against the brake-and-tyre model's prediction and the recorded baseline.
//! The pinned checks (steady decel, 100 km/h, setting off) are in `passenger_mass_braking_pins.rs`.
use opts_sim::vehicle::brakes::{APPLY_TAU_S, BRAKE_FACTOR};
use opts_sim::VehicleSimulation;

#[allow(dead_code)]
#[path = "passenger_mass_braking/support.rs"]
mod support;
use support::*;

/// M-0124 criterion 3 (owner decision 2026-11-24): the loaded stop from 50 km/h is at least this
/// much longer than the empty stop.
const MIN_LONGER_STOP_FRACTION: f32 = 0.20;
/// M-0124 criterion 3 (owner decision 2026-12-10): each stop from 50 km/h must agree with the
/// brake-and-tyre model's prediction (`predicted_stop_m`) within this tolerance. The tolerance
/// is the default 5 %; the model's own error on each bus is printed by the test.
const STOP_MODEL_TOLERANCE: f32 = 0.05;
/// Pinned value from this codebase (owner decision 2026-12-10: kept as it is). The empty bus's
/// stop from 50 km/h, measured on 2026-11-24 with the brake parameters of `BRAKE_FACTOR`, the
/// axles' rated force and `ROAD_FRICTION` (no passengers, the setting off). It is not an
/// independent value from before the change. The empty stop must stay within 1 % of it.
const EMPTY_STOP_50_KMH_BASELINE_M: f32 = 13.7742;

/// Stop from `kmh` as the sim runs it, with the axle loads it reports after each step.
/// Returns the stop distance and the (speed, axle loads) record per step.
fn recorded_stop(sim: &mut VehicleSimulation, kmh: f32) -> (f32, Vec<(f32, Vec<f32>)>) {
    brake_from(sim, kmh);
    let start = sim.chassis.position;
    let mut record = Vec::new();
    let mut t = 0.0;
    while sim.chassis.forward_speed_m_s() > 0.0 && t < 60.0 {
        let speed = sim.chassis.forward_speed_m_s();
        sim.step(DT);
        let loads: Vec<f32> = {
            let body = sim.body.as_ref().unwrap();
            (0..sim.axles.len()).map(|i| body.axle_load_n(i)).collect()
        };
        record.push((speed, loads));
        t += DT;
    }
    ((sim.chassis.position - start).length(), record)
}

/// Stop distance predicted by the brake-and-tyre model, integrated on its own: pressure
/// `1 - e^(-t / APPLY_TAU_S)`, each axle force `min(BRAKE_FACTOR * rated, ROAD_FRICTION * load)`
/// with the recorded loads, decel `(sum F + rolling + drag) / m` with the expected mass.
fn predicted_stop_m(sim: &VehicleSimulation, people: usize, record: &[(f32, Vec<f32>)]) -> f32 {
    let m = expected_mass(people);
    let caps: Vec<f32> = sim
        .axles
        .iter()
        .map(|a| BRAKE_FACTOR * a.config.max_force_n)
        .collect();
    let rolling = sim.drivetrain.rolling_coefficient * m * G;
    let mut v = record[0].0;
    let mut x = 0.0;
    for (i, (_, loads)) in record.iter().enumerate() {
        if v <= 0.0 {
            break;
        }
        let pressure = 1.0 - (-((i + 1) as f32) * DT / APPLY_TAU_S).exp();
        let brake: f32 = caps
            .iter()
            .zip(loads)
            .map(|(c, l)| (c * pressure).min(sim.road_friction * l))
            .sum();
        let drag = sim.drivetrain.aero.compute_drag_force(v);
        v -= (brake + rolling + drag) / m * DT;
        x += v.max(0.0) * DT;
    }
    x
}

#[test]
fn a_loaded_bus_stops_longer_from_fifty_as_the_brake_model_predicts() {
    let mut empty = bus(0);
    let mut loaded = bus(LOADED_PEOPLE);
    let (d_e, rec_e) = recorded_stop(&mut empty, 50.0);
    let (d_l, rec_l) = recorded_stop(&mut loaded, 50.0);
    let p_e = predicted_stop_m(&empty, 0, &rec_e);
    let p_l = predicted_stop_m(&loaded, LOADED_PEOPLE, &rec_l);
    let err_e = (d_e / p_e - 1.0).abs();
    let err_l = (d_l / p_l - 1.0).abs();
    eprintln!(
        "50 km/h stop: empty {d_e:.4} m, model {p_e:.4} m ({:.2} %); loaded {d_l:.4} m, model {p_l:.4} m ({:.2} %); ratio {:.4}",
        100.0 * err_e,
        100.0 * err_l,
        d_l / d_e
    );
    assert!(d_l > d_e, "loaded {d_l:.2} m, empty {d_e:.2} m");
    // Criterion 3 model check (owner decision 2026-12-10): both stops agree with the model.
    assert!(
        err_e <= STOP_MODEL_TOLERANCE,
        "empty stop {d_e:.4} m vs model {p_e:.4} m: {:.2} %, tolerance {:.0} %",
        100.0 * err_e,
        100.0 * STOP_MODEL_TOLERANCE
    );
    assert!(
        err_l <= STOP_MODEL_TOLERANCE,
        "loaded stop {d_l:.4} m vs model {p_l:.4} m: {:.2} %, tolerance {:.0} %",
        100.0 * err_l,
        100.0 * STOP_MODEL_TOLERANCE
    );
    // Criterion 3 thresholds (owner decision 2026-11-24).
    let longer = d_l / d_e - 1.0;
    assert!(
        longer >= MIN_LONGER_STOP_FRACTION,
        "loaded stop {:.1} % longer, threshold {:.0} %",
        100.0 * longer,
        100.0 * MIN_LONGER_STOP_FRACTION
    );
    // Recorded empty baseline (within 1 %).
    assert!(
        (d_e - EMPTY_STOP_50_KMH_BASELINE_M).abs() <= 0.01 * EMPTY_STOP_50_KMH_BASELINE_M,
        "empty stop {d_e:.4} m vs recorded baseline {EMPTY_STOP_50_KMH_BASELINE_M} m"
    );
}
