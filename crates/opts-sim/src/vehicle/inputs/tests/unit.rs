//! Unit tests of `opts-sim/src/vehicle/inputs.rs`.

use super::*;

#[test]
fn test_inputs_clamping() {
    let mut inputs = VehicleInputs::new();
    inputs.set_steering(2.5);
    assert!((inputs.steering() - 1.0).abs() < f32::EPSILON);

    inputs.set_steering(-3.0);
    assert!((inputs.steering() - -1.0).abs() < f32::EPSILON);

    inputs.set_throttle(1.5);
    assert!((inputs.throttle() - 1.0).abs() < f32::EPSILON);

    inputs.set_throttle(-0.5);
    assert!((inputs.throttle() - 0.0).abs() < f32::EPSILON);

    inputs.set_service_brake(1.2);
    assert!((inputs.service_brake() - 1.0).abs() < f32::EPSILON);

    inputs.set_service_brake(-0.2);
    assert!((inputs.service_brake() - 0.0).abs() < f32::EPSILON);
}

#[test]
fn test_braking_detection() {
    let mut inputs = VehicleInputs::new();
    assert!(inputs.is_braking()); // default parking brake engaged

    inputs.set_parking_brake(false);
    assert!(!inputs.is_braking());

    inputs.set_service_brake(0.1);
    assert!(inputs.is_braking());

    inputs.set_service_brake(0.0);
    inputs.set_retarder_stage(2);
    assert!(inputs.is_braking());
}
