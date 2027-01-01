//! Unit tests of `opts-sim/src/vehicle/consist.rs`.

use super::*;

fn load(mass_kg: f32, axles: &[(f32, bool)]) -> UnitLoad {
    UnitLoad {
        mass_kg,
        axles: axles
            .iter()
            .map(|&(y, d)| UnitAxle {
                longitudinal_m: y,
                is_driven: d,
                rated_n: DEFAULT_RATED_AXLE_N,
            })
            .collect(),
    }
}

#[test]
fn axle_loads_sum_to_the_weight() {
    for u in [
        load(9_000.0, &[(-3.0, true)]),
        load(9_000.0, &[(-1.0, false), (-5.0, true)]),
        load(9_000.0, &[(2.0, false), (-1.0, true), (-3.0, false)]),
    ] {
        let sum: f32 = u.axle_loads_n().iter().sum();
        assert!((sum - 9_000.0 * GRAVITY).abs() < 1.0, "{sum}");
    }
}

#[test]
fn driven_and_braked_sums_follow_the_flags() {
    let a = |d| UnitAxle {
        longitudinal_m: 0.0,
        is_driven: d,
        rated_n: DEFAULT_RATED_AXLE_N,
    };
    let (driven, braked) = driven_and_braked_load_n(&[(a(true), 100.0), (a(false), 50.0)]);
    assert_eq!((driven, braked), (100.0, 150.0));
}
