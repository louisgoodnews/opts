//! Unit tests of `opts-sim-rail/src/pantograph.rs`.

use super::*;

#[test]
fn no_contact_or_lowered_gives_zero_power() {
    let mut panto = Pantograph::new(2.0);
    assert_eq!(panto.available_power_w(true, 750.0, 480_000.0), 0.0);
    assert_eq!(panto.line_voltage_v(), 0.0);

    panto.raise();
    panto.step(1.0);
    assert_eq!(panto.state, PantographState::Raising);
    assert_eq!(panto.available_power_w(true, 750.0, 480_000.0), 0.0);

    panto.step(1.0);
    assert_eq!(panto.state, PantographState::Raised);
    assert_eq!(panto.available_power_w(false, 750.0, 480_000.0), 0.0);
    assert_eq!(panto.available_power_w(true, 0.0, 480_000.0), 0.0);
}

#[test]
fn raised_with_energized_wire_delivers_power() {
    let mut panto = Pantograph::new(2.0);
    panto.raise();
    panto.step(2.5);
    assert_eq!(panto.state, PantographState::Raised);
    assert_eq!(panto.available_power_w(true, 750.0, 480_000.0), 480_000.0);
    assert_eq!(panto.line_voltage_v(), 750.0);

    panto.lower();
    panto.step(0.5);
    assert_eq!(panto.state, PantographState::Lowering);
    assert_eq!(panto.available_power_w(true, 750.0, 480_000.0), 0.0);
    panto.step(2.0);
    assert_eq!(panto.state, PantographState::Lowered);
}

#[test]
fn zero_or_negative_dt_is_a_noop() {
    let mut panto = Pantograph::new(2.0);
    panto.raise();
    panto.step(0.0);
    panto.step(-1.0);
    assert_eq!(panto.extension(), 0.0);
}
