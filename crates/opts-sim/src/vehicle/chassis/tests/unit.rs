//! Unit tests of `opts-sim/src/vehicle/chassis.rs`.

use super::*;

#[test]
fn test_chassis_acceleration_and_position() {
    let mut chassis = ChassisState::new(10_000.0, Vec2::ZERO, 0.0);
    let force_10kn = 10_000.0; // a = 1.0 m/s^2

    for _ in 0..10 {
        chassis.integrate(force_10kn, 0.0, false, 0.1);
    }

    // After 1.0 second at a = 1.0 m/s^2, speed ~ 1.0 m/s
    assert!((chassis.forward_speed_m_s() - 1.0).abs() < 0.05);
    // Position along Y axis must be positive
    assert!(chassis.position.y > 0.0);
}

#[test]
fn test_zero_speed_clamping_under_braking() {
    let mut chassis = ChassisState::new(10_000.0, Vec2::ZERO, 0.0);
    chassis.local_velocity = Vec2::new(0.0, 0.02); // 2 cm/s residual creep

    // Braking with small negative force
    chassis.integrate(-500.0, 0.0, true, 0.1);

    // Clamping must bring speed exactly to 0.0
    assert_eq!(chassis.forward_speed_m_s(), 0.0);
}
