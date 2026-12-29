//! Tests for VBL unit parity (M-0203) and VBL-lowered script execution & diagnostics (M-0204).

use opts_script_lang::{
    check, compile, map_vbl_error_code, parse, ErrorCode, Frame, Runtime, Unit, VblDiagnostic,
};

#[test]
fn all_vbl_units_round_trip_and_check() {
    let words = [
        ("bar", Unit::Bar),
        ("kPa", Unit::Kpa),
        ("kW", Unit::Kw),
        ("kN", Unit::Kn),
        ("t", Unit::Tonne),
        ("deg", Unit::Deg),
        ("rad", Unit::Rad),
        ("K", Unit::Kelvin),
        ("Hz", Unit::Hz),
        ("dB", Unit::Db),
    ];
    for (word, expected) in words {
        assert_eq!(Unit::from_word(word), Some(expected), "word: {word}");
    }

    let src = "\
script vehicle \"vbl_units\" {
  let pressure = 8.5 bar
  let power = 210.0 kW
  let freq = 900.0 Hz
  let gain = -3.0 dB
}
";
    let script = parse("vbl_units.script", src).expect("parse");
    assert!(check("vbl_units.script", &script).is_ok());
}

#[test]
fn vbl_unit_mismatch_reports_type_mismatch() {
    let src = "\
script vehicle \"bad_units\" {
  let pressure = 8.0 bar
  let freq = 900.0 Hz
  let bad = pressure + freq
}
";
    let script = parse("bad.script", src).expect("parse");
    let errs = check("bad.script", &script).expect_err("unit mismatch");
    assert!(
        errs.iter().any(|d| d.code == ErrorCode::TypeMismatch),
        "expected TypeMismatch, got {errs:?}"
    );
}

#[test]
fn vbl_lowered_vehicle_script_compiles_and_runs_within_budget() {
    let src = "\
script vehicle \"street_19\" {
  let speed = 0.0
  let target = 50.0
  on spawn {
    speed = 0.0
  }
  on tick(ctx) {
    if speed < target {
      speed = speed + 1.0
    }
  }
}
";
    let script = parse("street_19.script", src).expect("parse");
    let program = compile("street_19.script", &script).expect("compile");
    let mut runtime = Runtime::new(program, 0, 1000).expect("runtime");
    assert!(runtime.spawn(), "spawn faults: {:?}", runtime.take_faults());
    let ok = runtime.tick(Frame { step: 1, dt: 0.05 });
    assert!(ok, "faults: {:?}", runtime.take_faults());
}

#[test]
fn vbl_diagnostics_preserve_span_and_map_codes() {
    let diag = VblDiagnostic::from_vbl("unit_mismatch", "bar + Hz", "bus.vbl", 12, 7);
    assert_eq!(diag.code, ErrorCode::TypeMismatch);
    assert_eq!(
        (diag.path.as_str(), diag.line, diag.column),
        ("bus.vbl", 12, 7)
    );
    assert_eq!(map_vbl_error_code("unknown_kind"), ErrorCode::Unsupported);
}
