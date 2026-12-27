//! The VM runs checked scripts: the lamp slice, faults, the budget, widening and short circuits.

use opts_script_lang::{check, compile, parse, Event, FaultKind, Frame, Runtime, Value};

const LAMP: &str = include_str!("fixtures/good/object_lamp.script");

/// Parses, checks and compiles `source`, then creates its runtime on entity 7.
fn runtime(source: &str, budget: u64) -> Runtime {
    let script = parse("test.script", source).unwrap_or_else(|found| panic!("{found:?}"));
    check("test.script", &script).unwrap_or_else(|found| panic!("{found:?}"));
    let program = compile("test.script", &script).unwrap_or_else(|found| panic!("{found:?}"));
    Runtime::new(program, 7, budget).unwrap_or_else(|found| panic!("{found:?}"))
}

fn frame(step: i64) -> Frame {
    Frame { step, dt: 0.02 }
}

#[test]
fn lamp_prints_once_and_toggles_every_period() {
    let mut rt = runtime(LAMP, 1000);
    assert!(rt.spawn());
    assert_eq!(rt.take_printed(), ["lamp ready"]);
    for step in 0..24 {
        assert!(rt.tick(frame(step)));
    }
    assert_eq!(rt.output("lit"), Some(&Value::Bool(false)));
    assert!(rt.tick(frame(24)));
    assert_eq!(rt.output("lit"), Some(&Value::Bool(true)));
    for step in 25..50 {
        assert!(rt.tick(frame(step)));
    }
    assert_eq!(rt.output("lit"), Some(&Value::Bool(false)));
    assert!(rt.take_faults().is_empty());
}

const PROBE: &str = r#"
script object "probe" {
  on tick(ctx) {
    self.lit = not self.lit
    let share: int = 10 / (ctx.step - 3)
  }
}
"#;

#[test]
fn a_fault_aborts_one_call_and_keeps_the_last_committed_output() {
    let mut rt = runtime(PROBE, 1000);
    let results: Vec<bool> = (0..6).map(|step| rt.tick(frame(step))).collect();
    assert_eq!(results, [true, true, true, false, true, true]);
    assert_eq!(rt.output("lit"), Some(&Value::Bool(true)));
    let faults = rt.take_faults();
    assert_eq!(faults.len(), 1);
    assert_eq!(faults[0].entity, 7);
    assert_eq!(faults[0].kind, FaultKind::DivideByZero);
    assert_eq!(faults[0].line, 5);
    assert_eq!(faults[0].event, Some(Event::Tick));
    assert!(!faults[0].disabled);
}

const ALWAYS_FAULTS: &str = r#"
script object "bad" {
  on spawn {
    print("up")
  }
  on tick(ctx) {
    let share: int = 1 / (ctx.step - ctx.step)
  }
}
"#;

#[test]
fn three_faults_in_a_row_disable_the_handler_only() {
    let mut rt = runtime(ALWAYS_FAULTS, 1000);
    let results: Vec<bool> = (0..4).map(|step| rt.tick(frame(step))).collect();
    assert_eq!(results, [false, false, false, false]);
    assert!(rt.disabled(Event::Tick));
    assert!(!rt.disabled(Event::Spawn));
    let faults = rt.take_faults();
    assert_eq!(faults.len(), 3);
    assert!(faults[2].disabled);
    assert!(faults[2].message().contains("disabled"));
    assert!(rt.spawn());
    assert_eq!(rt.take_printed(), ["up"]);
}

const SPIN: &str = r#"
script object "spin" {
  let ticks: int = 0
  on tick(ctx) {
    self.lit = true
    while true {
      ticks = ticks + 1
    }
  }
}
"#;

#[test]
fn budget_stops_after_exactly_the_count_and_drops_the_writes() {
    let mut first = runtime(SPIN, 100);
    assert!(!first.tick(frame(0)));
    assert_eq!(first.last_instructions(), 100);
    assert_eq!(first.take_faults()[0].kind, FaultKind::Budget(100));
    assert_eq!(first.output("lit"), Some(&Value::Bool(false)));
    assert_eq!(first.state(), [Value::Int(0)]);

    let mut again = runtime(SPIN, 100);
    assert!(!again.tick(frame(0)));
    assert_eq!(again.last_instructions(), 100);

    let mut longer = runtime(SPIN, 101);
    assert!(!longer.tick(frame(0)));
    assert_eq!(longer.last_instructions(), 101);
}

const WIDENING: &str = r#"
script object "calc" {
  let level: float = 3
  let whole = 7 / 2
  let ratio = 7 / 2.0
  on tick(ctx) {
    level = level / 2
  }
}
"#;

#[test]
fn int_widens_into_float_variables_and_mixed_arithmetic_is_float() {
    let mut rt = runtime(WIDENING, 1000);
    assert_eq!(rt.state()[0], Value::Float(3.0));
    assert_eq!(rt.state()[1], Value::Int(3));
    assert_eq!(rt.state()[2], Value::Float(3.5));
    assert!(rt.tick(frame(0)));
    assert_eq!(rt.state()[0], Value::Float(1.5));
}

const SHORT: &str = r#"
script object "gate" {
  on tick(ctx) {
    self.lit = ctx.step != 0 and 10 / ctx.step > 1
  }
}
"#;

#[test]
fn and_does_not_evaluate_the_right_side_when_the_left_is_false() {
    let mut rt = runtime(SHORT, 1000);
    assert!(rt.tick(frame(0)));
    assert_eq!(rt.output("lit"), Some(&Value::Bool(false)));
    assert!(rt.tick(frame(2)));
    assert_eq!(rt.output("lit"), Some(&Value::Bool(true)));
    assert!(rt.take_faults().is_empty());
}
