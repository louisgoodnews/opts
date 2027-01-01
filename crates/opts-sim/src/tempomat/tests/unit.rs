//! Unit tests of `opts-sim/src/tempomat.rs`.

use super::*;

#[test]
fn engages_only_in_drive_at_or_above_20_kmh() {
    let mut t = Tempomat::new();
    assert!(!t.toggle(19.9 / 3.6, GearPosition::Drive));
    assert!(!t.is_active());

    assert!(!t.toggle(40.0 / 3.6, GearPosition::Neutral));
    assert!(!t.toggle(40.0 / 3.6, GearPosition::Reverse));
    assert!(!t.is_active());

    assert!(t.toggle(20.0 / 3.6, GearPosition::Drive));
    assert_eq!(
        t.target_speed_kmh().map(|v| (v * 10.0).round()),
        Some(200.0)
    );
}

#[test]
fn brake_throttle_second_press_and_neutral_cancel_hold() {
    let speed = 50.0 / 3.6;

    let mut t = Tempomat::new();
    assert!(t.toggle(speed, GearPosition::Drive));
    assert_eq!(
        t.update(speed, GearPosition::Drive, false, true, 0.05),
        None
    );
    assert!(!t.is_active());

    assert!(t.toggle(speed, GearPosition::Drive));
    assert_eq!(
        t.update(speed, GearPosition::Drive, true, false, 0.05),
        None
    );
    assert!(!t.is_active());

    assert!(t.toggle(speed, GearPosition::Drive));
    assert!(!t.toggle(speed, GearPosition::Drive));
    assert!(!t.is_active());

    assert!(t.toggle(speed, GearPosition::Drive));
    assert_eq!(
        t.update(speed, GearPosition::Neutral, false, false, 0.05),
        None
    );
    assert!(!t.is_active());
}

#[test]
fn downhill_overspeed_commands_zero_throttle_and_level_road_holds_speed() {
    let target = 50.0 / 3.6;
    let mut t = Tempomat::new();
    assert!(t.toggle(target, GearPosition::Drive));
    assert_eq!(
        t.update(target + 3.0, GearPosition::Drive, false, false, 0.1),
        Some(0.0)
    );

    let mut speed = target;
    let dt = 0.05_f32;
    for _ in 0..200 {
        let throttle = t
            .update(speed, GearPosition::Drive, false, false, dt)
            .expect("remains active");
        let accel = throttle * 1.8 - 0.012 * speed - 0.0005 * speed * speed;
        speed += accel * dt;
    }
    let err_kmh = (speed - target).abs() * 3.6;
    assert!(
        err_kmh < 0.5,
        "speed drift {err_kmh:.3} km/h exceeded 0.5 km/h"
    );
}
