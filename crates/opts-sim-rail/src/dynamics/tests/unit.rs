//! Unit tests for `super` (`dynamics.rs`).

use super::*;

fn go() -> RailInput {
    RailInput {
        traction: 1.0,
        direction: 1,
        ..Default::default()
    }
}

pub(super) fn freight() -> (RailDynamics, RailDynamics) {
    // One 84 t locomotive and twenty 40 t wagons (884 t): what a long `.zug` is.
    let train = RailDynamics::for_consist(ConsistLoad {
        total_kg: 884_000.0,
        powered_kg: 84_000.0,
        braked_kg: 884_000.0,
    });
    (train, RailDynamics::tram(84_000.0))
}

/// The force that produced `a` on `d` at speed `v`: mass times acceleration plus resistance.
pub(super) fn pull_n(d: &RailDynamics, a: f32, v: f32) -> f32 {
    a * d.mass_kg + d.davis_a + d.davis_b * v + d.davis_c * v * v
}

#[test]
fn line_power_from_pantograph_gates_traction() {
    use crate::pantograph::Pantograph;
    let base = RailDynamics::tram(30_000.0);
    let mut panto = Pantograph::new(1.0);
    let input = go();

    // Lowered pantograph -> 0 W -> no traction force (only running resistance).
    let off = base.with_line_power(panto.available_power_w(true, 750.0, base.power_w));
    assert!(pull_n(&off, off.acceleration(0.0, 0.0, &input), 0.0).abs() < 1e-3);

    // Raised on an energized wire -> full traction force.
    panto.raise();
    panto.step(1.0);
    let on = base.with_line_power(panto.available_power_w(true, 750.0, base.power_w));
    assert!(pull_n(&on, on.acceleration(0.0, 0.0, &input), 0.0) > 10_000.0);
}

mod drive;
mod mass;
