//! The VM on values: int and float never mix (decision 0076), and `and` short-circuits.

use opts_script_lang::{check, compile, parse, FaultKind, Frame, Runtime, Value};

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

const FLOATS: &str = r#"
script object "calc" {
  let level: float = 3.0
  let whole = 7 / 2
  let ratio = 7.0 / 2.0
  on tick(ctx) {
    level = level / 2.0
  }
}
"#;

#[test]
fn floats_stay_float_and_int_division_stays_int() {
    let mut rt = runtime(FLOATS, 1000);
    assert_eq!(rt.state()[0], Value::Float(3.0));
    assert_eq!(rt.state()[1], Value::Int(3));
    assert_eq!(rt.state()[2], Value::Float(3.5));
    assert!(rt.tick(frame(0)));
    assert_eq!(rt.state()[0], Value::Float(1.5));
}

const INT_INTO_FLOAT: &str = r#"
script object "calc" {
  let level: float = 3.0
  on tick(ctx) {
    level = 2
  }
}
"#;

#[test]
fn an_int_written_over_a_float_is_a_fault_and_keeps_the_state() {
    let script = parse("test.script", INT_INTO_FLOAT).unwrap_or_else(|found| panic!("{found:?}"));
    // Strict checker rejects it at check time (decision 0076, OPTS-221).
    assert!(check("test.script", &script).is_err());
    // Compiling directly still exercises the VM runtime guard.
    let program = compile("test.script", &script).unwrap_or_else(|found| panic!("{found:?}"));
    let mut rt = Runtime::new(program, 7, 1000).unwrap_or_else(|found| panic!("{found:?}"));
    assert!(!rt.tick(frame(0)));
    assert_eq!(rt.state()[0], Value::Float(3.0));
    let faults = rt.take_faults();
    assert_eq!(faults[0].kind, FaultKind::MixedNumbers);
    assert!(faults[0].message().contains("decision 0076"));
}

#[test]
fn int_and_float_in_one_expression_fault_at_start() {
    let script = parse(
        "mix.script",
        "script object \"mix\" {\n  let ratio = 7 / 2.0\n}\n",
    )
    .unwrap_or_else(|found| panic!("{found:?}"));
    let program = compile("mix.script", &script).unwrap_or_else(|found| panic!("{found:?}"));
    let fault = Runtime::new(program, 7, 1000).expect_err("mixed numbers fault");
    assert_eq!(fault.kind, FaultKind::MixedNumbers);
    assert_eq!((fault.line, fault.event), (2, None));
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
