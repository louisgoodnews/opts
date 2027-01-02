//! Unit tests for `super` (`spec.rs`): invalid data is an error, not a panic.

use super::*;
use crate::first_bus;

fn error(change: impl FnOnce(&mut DriveSpec)) -> SpecError {
    let mut spec = first_bus();
    change(&mut spec);
    spec.check().expect_err("the data is invalid")
}

#[test]
fn the_first_bus_is_valid() {
    let spec = first_bus().check().expect("valid data");
    assert_eq!(spec.get().peak_torque(), 1_200.0);
    assert_eq!(spec.get().inertia_at_wheels(), 50.0);
}

#[test]
fn zero_and_non_finite_values_are_errors() {
    assert_eq!(
        error(|s| s.battery.series_resistance = 0.0),
        SpecError::NotPositive {
            field: "battery.series_resistance",
            value: 0.0
        }
    );
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        for change in [
            (|s, v| s.motor.resistance = v) as fn(&mut DriveSpec, f64),
            |s, v| s.motor.inductance = v,
            |s, v| s.inverter.max_current = v,
            |s, v| s.battery.capacity_ah = v,
            |s, v| s.gear.ratio = v,
            |s, v| s.brake.fade_speed = v,
        ] {
            assert!(matches!(
                error(|s| change(s, bad)),
                SpecError::NotPositive { .. }
            ));
        }
    }
}

#[test]
fn values_outside_their_range_are_errors() {
    for change in [
        (|s| s.gear.efficiency = 1.1) as fn(&mut DriveSpec),
        |s| s.gear.efficiency = 0.0,
        |s| s.battery.max_charge = 1.5,
        |s| s.brake.release_share = f64::NAN,
        |s| s.motor.iron_loss = -1.0,
    ] {
        assert!(matches!(error(change), SpecError::OutOfRange { .. }));
    }
}

#[test]
fn empty_ranges_are_errors() {
    assert!(matches!(
        error(|s| s.battery.min_voltage = s.battery.max_voltage),
        SpecError::EmptyRange { .. }
    ));
    assert!(matches!(
        error(|s| s.battery.min_charge = s.battery.max_charge),
        SpecError::EmptyRange { .. }
    ));
}

#[test]
fn a_broken_cell_table_is_an_error() {
    for change in [
        (|s| s.battery.cell_table.clear()) as fn(&mut DriveSpec),
        |s| s.battery.cell_table.truncate(1),
        |s| s.battery.cell_table.swap(1, 2),
        |s| s.battery.cell_table[0].charge = 0.05,
        |s| s.battery.cell_table[3].voltage = f64::NAN,
        |s| s.battery.cell_table[3].voltage = 1.0,
    ] {
        assert_eq!(error(change), SpecError::CellTable);
    }
}
