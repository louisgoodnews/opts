//! Tests of the electrics breakdown bridge (M-0157): a fault reaches the scripts' busbar, the
//! repair brings it back, and nothing happens with the setting off.

use super::*;

/// A stand-in for the electrics: the busbar is on unless the flag is set.
const ELECTRICS: &str = "\
{init}
    1 (S.L.elec_busbar_main)
{end}
{frame}
    (L.L.elec_failure_general) 0.5 >
    {if}
        0 (S.L.elec_busbar_main)
    {else}
        1 (S.L.elec_busbar_main)
    {endif}
{end}
";

fn engine() -> ScriptEngine {
    let (mut e, diags) = ScriptEngine::from_sources(&[("t.osc", ELECTRICS)]);
    assert!(diags.is_empty(), "{diags:?}");
    e.run_init();
    e
}

/// One step of the bridge with `distance_m` driven.
fn step(
    e: &mut ScriptEngine,
    var: u32,
    fault: &mut ElectricsFault,
    flagged: &mut bool,
    mode: BreakdownMode,
    distance_m: f32,
) {
    step_electrics(e, var, fault, flagged, mode, distance_m);
}

#[test]
fn a_fault_sets_the_flag_and_the_scripts_take_the_busbar_down() {
    let mut e = engine();
    let var = electrics_flag_of(&mut e).expect("the electrics script drives the busbar");
    let mut fault = ElectricsFault::new(FAULT_SEED);
    let mut flagged = false;
    e.run_frame(0.02, false);
    assert_eq!(e.get("elec_busbar_main"), 1.0, "healthy electrics");

    let left = fault.distance_left_m();
    step(
        &mut e,
        var,
        &mut fault,
        &mut flagged,
        BreakdownMode::On,
        left,
    );
    assert_eq!(e.get(ELECTRICS_FLAG_VAR), 1.0, "the flag is set");
    e.run_frame(0.02, false);
    assert_eq!(e.get("elec_busbar_main"), 0.0, "the busbar stays off");
}

#[test]
fn repair_clears_the_flag_and_the_busbar_comes_back() {
    let mut e = engine();
    let var = electrics_flag_of(&mut e).expect("electrics");
    let mut fault = ElectricsFault::new(FAULT_SEED);
    let mut flagged = false;
    step(
        &mut e,
        var,
        &mut fault,
        &mut flagged,
        BreakdownMode::On,
        f32::MAX,
    );
    e.run_frame(0.02, false);
    assert_eq!(e.get("elec_busbar_main"), 0.0);

    fault.repair();
    step(
        &mut e,
        var,
        &mut fault,
        &mut flagged,
        BreakdownMode::On,
        0.0,
    );
    assert_eq!(e.get(ELECTRICS_FLAG_VAR), 0.0, "the flag is cleared");
    e.run_frame(0.02, false);
    assert_eq!(e.get("elec_busbar_main"), 1.0, "the busbar is back");
}

#[test]
fn with_the_mode_off_no_distance_brings_a_fault_and_nothing_is_written() {
    let mut e = engine();
    let var = electrics_flag_of(&mut e).expect("electrics");
    let mut fault = ElectricsFault::new(FAULT_SEED);
    let mut flagged = false;
    step(
        &mut e,
        var,
        &mut fault,
        &mut flagged,
        BreakdownMode::Off,
        f32::MAX,
    );
    assert!(
        !fault.is_failed(),
        "the default mode never breaks the vehicle"
    );
    assert!(!flagged);
    assert_eq!(e.get(ELECTRICS_FLAG_VAR), 0.0, "the flag is not written");
}

#[test]
fn switching_the_mode_off_clears_a_standing_fault() {
    let mut e = engine();
    let var = electrics_flag_of(&mut e).expect("electrics");
    let mut fault = ElectricsFault::new(FAULT_SEED);
    let mut flagged = false;
    step(
        &mut e,
        var,
        &mut fault,
        &mut flagged,
        BreakdownMode::On,
        f32::MAX,
    );
    step(
        &mut e,
        var,
        &mut fault,
        &mut flagged,
        BreakdownMode::Off,
        0.0,
    );
    assert!(!fault.is_failed());
    assert_eq!(e.get(ELECTRICS_FLAG_VAR), 0.0);
}

#[test]
fn a_vehicle_without_electrics_scripts_has_no_flag() {
    let (mut e, _) = ScriptEngine::from_sources(&[("t.osc", "{init}\n{end}\n")]);
    assert_eq!(electrics_flag_of(&mut e), None);
}
