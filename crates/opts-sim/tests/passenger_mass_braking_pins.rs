//! Braking margin of the dynamic mass, the pinned checks (M-0124 criterion 3): the steady brake
//! deceleration per axle, the intended 100 km/h softer braking, and the setting-off stop.
use opts_sim::vehicle::brakes::BRAKE_FACTOR;
use opts_sim::VehicleSimulation;

#[allow(dead_code)]
#[path = "passenger_mass_braking/support.rs"]
mod support;
use support::*;

/// Intended behaviour (owner decision 2026-11-24): at 100 km/h the loaded bus brakes about 19 %
/// softer than the empty bus: the brake force rises by about 25 % while the mass rises by 55 %
/// (the loaded front axle reaches its brake cap; both rear axles are tyre-limited).
const LOADED_SOFTER_FRACTION: f32 = 0.19;

#[test]
fn the_steady_brake_decel_is_the_capped_or_tyre_limited_force_over_the_expected_mass() {
    // After the pressure has built up (2 s at 1 - e^(-2/0.30) = 0.9989), per axle:
    // F_i = min(BRAKE_FACTOR * rated_i, mu * load_i), a = (sum F_i + c_r * m * g + drag) / m.
    for people in [0, LOADED_PEOPLE] {
        let mut sim = bus(people);
        let m = expected_mass(people);
        let (dt_win, loads, v0, v1) = decel_from(&mut sim, 100.0);
        let caps: Vec<f32> = sim
            .axles
            .iter()
            .map(|a| BRAKE_FACTOR * a.config.max_force_n)
            .collect();
        let forces: Vec<f32> = caps
            .iter()
            .zip(&loads)
            .map(|(c, l)| c.min(sim.road_friction * l))
            .collect();
        let v_mid = 0.5 * (v0 + v1);
        let drag = sim.drivetrain.aero.compute_drag_force(v_mid);
        let rolling = sim.drivetrain.rolling_coefficient * m * G;
        let expected = (forces.iter().sum::<f32>() + rolling + drag) / m;
        let measured = (v0 - v1) / dt_win;
        eprintln!(
            "people {people}: m {m:.0} kg, axle loads {loads:.0?}, caps {caps:.0?}, forces {forces:.0?}, rolling {rolling:.0} N, drag {drag:.0} N, decel expected {expected:.4} m/s2, measured {measured:.4} m/s2"
        );
        assert!(
            (measured - expected).abs() <= 0.02 * expected,
            "people {people}: decel {measured:.4} vs {expected:.4} m/s2"
        );
    }
}

#[test]
fn the_loaded_bus_brakes_softer_at_100_kmh_because_its_brake_force_rises_less_than_its_mass() {
    // Intended (owner decision 2026-11-24, card note). Both buses' rear axles are tyre-limited
    // (mu * load_rear, below the brake cap). The empty front axle is tyre-limited too, but the
    // loaded front axle reaches its brake cap, so the total brake force rises by about 25 % while
    // the mass rises by 55 %: the loaded bus decelerates about 19 % less than the empty one.
    // Pinned so that a change to this behaviour is a visible decision.
    let mut empty = bus(0);
    let mut loaded = bus(LOADED_PEOPLE);
    let (dt_e, loads_e, v0_e, v1_e) = decel_from(&mut empty, 100.0);
    let (dt_l, loads_l, v0_l, v1_l) = decel_from(&mut loaded, 100.0);
    let decel_e = (v0_e - v1_e) / dt_e;
    let decel_l = (v0_l - v1_l) / dt_l;
    let cap_rear = BRAKE_FACTOR * empty.axles[1].config.max_force_n;
    let rear_force_l = loaded.road_friction * loads_l[1];
    eprintln!(
        "100 km/h: empty decel {decel_e:.4} m/s2 (rear load {:.0} N), loaded decel {decel_l:.4} m/s2 (rear load {:.0} N, rear tyre limit {rear_force_l:.0} N, rear cap {cap_rear:.0} N)",
        loads_e[1], loads_l[1]
    );
    // The loaded rear axle is tyre-limited: below its cap, and at mu times its load.
    assert!(
        rear_force_l < cap_rear,
        "loaded rear axle is not tyre-limited: {rear_force_l:.0} N vs cap {cap_rear:.0} N"
    );
    let softer = 1.0 - decel_l / decel_e;
    assert!(
        (softer - LOADED_SOFTER_FRACTION).abs() <= 0.01,
        "loaded decel {softer:.4} softer than empty, pinned {LOADED_SOFTER_FRACTION}"
    );
}

#[test]
fn with_no_people_the_stop_is_the_curb_mass_stop() {
    let mut a = VehicleSimulation::new_standard_bus(CURB_KG, 5.85);
    let mut b = bus(0);
    brake_from(&mut a, 50.0);
    brake_from(&mut b, 50.0);
    for _ in 0..(10.0 / DT) as usize {
        a.step(DT);
        b.step(DT);
    }
    assert_eq!(a.chassis.position, b.chassis.position);
    assert_eq!(a.consist_mass_kg(), CURB_KG);
}
