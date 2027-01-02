//! Unit tests of the script-owned battery charge (OPTS-042).

use super::*;

#[test]
fn a_script_owned_battery_takes_the_charge_of_electric_battery_and_is_not_drained_twice() {
    assert_eq!(ELECTRIC_CHARGE_VAR, "electric_battery");
    assert_eq!(ELECTRIC_CAPACITY_CONST, "electric_battery_capacity");
    let mut f = FuelState::full(FuelKind::Diesel, 300.0);
    assert_eq!(
        f.follow_charge(200.0, 250.0, 1.0),
        0.0,
        "no draw on the first call"
    );
    assert_eq!(f.kind, FuelKind::Electric);
    assert!((f.level() - 0.8).abs() < 1e-6);
    assert!((f.follow_charge(199.0, 250.0, 0.5) - 2.0).abs() < 1e-4);
    f.step(1.0, 3600.0);
    assert!(
        (f.content - 199.0).abs() < 1e-4,
        "the scripts drain it, not the model"
    );
    f.follow_charge(400.0, 250.0, 1.0);
    assert!((f.content - 250.0).abs() < 1e-6, "clamped to the capacity");
}
