//! Unit tests of `opts-bevy/src/ai_variables.rs`.

use super::*;

#[test]
fn lookups_ignore_case_and_default_to_zero() {
    let mut t = AiVariables::default();
    t.set("Wheel_Rotation_0_L", 1.5);
    assert_eq!(t.get("wheel_rotation_0_l"), 1.5);
    assert_eq!(t.get("WHEEL_ROTATION_0_L"), 1.5);
    t.set("wheel_rotation_0_l", 2.0);
    assert_eq!(t.get("Wheel_Rotation_0_L"), 2.0);
    assert_eq!(t.get("missing"), 0.0);
}

#[test]
fn the_engine_wins_over_the_table() {
    let (engine, _) = ScriptEngine::from_sources(&[("t.osc", "{init}\n 3 (S.L.x)\n{end}")]);
    let scripts = VehicleScripts::new(engine);
    scripts.engine.lock().unwrap().run_init();
    let mut table = AiVariables::default();
    table.set("x", 9.0);
    assert_eq!(
        VariableSource::of(Some(&scripts), Some(&table))
            .unwrap()
            .get("x"),
        3.0
    );
    assert_eq!(
        VariableSource::of(None, Some(&table)).unwrap().get("x"),
        9.0
    );
    assert!(VariableSource::of(None, None).is_none());
}
