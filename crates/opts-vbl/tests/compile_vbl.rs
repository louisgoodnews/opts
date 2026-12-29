//! End-to-end compilation tests for pure-Rust `opts-vbl` (`D-P23-2`).

use opts_script_lang::{Frame, Runtime};
use opts_vbl::{compile_vbl, VblError};

const SAMPLE_VBL: &str = r#"
// Clean-room sample vehicle script
vehicle MiniBus {
    params {
        mass: 18.5 tonne
        power: 260 kW
        regen: 140 kW
    }
}
"#;

#[test]
fn compiles_vbl_to_bytecode_and_ticks_deterministically() {
    let compiled = compile_vbl("mini_bus/behaviour.vbl", SAMPLE_VBL)
        .expect("sample .vbl should compile cleanly");
    assert_eq!(compiled.doc.name, "MiniBus");
    assert!(compiled.opts_script.contains("18500.00"));
    assert!(compiled.opts_script.contains("260000.00"));

    let mut runtime = Runtime::new(compiled.program, 0, 1_000).expect("runtime");
    assert!(runtime.spawn(), "spawn faults: {:?}", runtime.take_faults());
    let ok = runtime.tick(Frame { step: 1, dt: 0.05 });
    assert!(ok, "tick faults: {:?}", runtime.take_faults());
}

#[test]
fn rejects_missing_vehicle_header_with_span() {
    let err = compile_vbl("bad.vbl", "params {\n  mass: 100 kg\n}\n")
        .err()
        .unwrap();
    match err {
        VblError::Parse(diags) => {
            assert!(!diags.is_empty());
            assert_eq!(diags[0].path, "bad.vbl");
            assert_eq!(diags[0].line, 1);
        }
        other => panic!("expected parse error, got {other:?}"),
    }
}
