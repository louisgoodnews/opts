//! End-to-end compilation tests for pure-Rust `opts-vbl` (`D-P23-2`).

use opts_audio_curves::{evaluate_source, Distance};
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
    acoustics {
        room saloon lowpass 900 Hz gain -10 dB
        portal door_1.open between exterior saloon
    }
}
"#;

#[test]
fn compiles_vbl_to_bytecode_and_ticks_deterministically() {
    let compiled = compile_vbl("mini_bus/behaviour.vbl", SAMPLE_VBL)
        .expect("sample .vbl should compile cleanly");
    assert_eq!(compiled.doc.name, "MiniBus");
    assert_eq!(compiled.doc.rooms.len(), 1);
    assert_eq!(compiled.doc.rooms[0].name, "saloon");
    assert_eq!(compiled.doc.rooms[0].lowpass_hz, Some(900.0));
    assert_eq!(compiled.doc.rooms[0].gain_db, Some(-10.0));
    assert_eq!(compiled.doc.portals.len(), 1);
    assert_eq!(compiled.doc.portals[0].channel, "door_1.open");
    assert_eq!(compiled.rooms.len(), 1);
    assert_eq!(compiled.portals.len(), 1);
    let dist = Distance::new(5.0, 100.0);
    let sealed = evaluate_source(dist, 5.0, &compiled.rooms[0], None);
    let half = evaluate_source(
        dist,
        5.0,
        &compiled.rooms[0],
        Some((&compiled.portals[0], 0.5)),
    );
    let open = evaluate_source(
        dist,
        5.0,
        &compiled.rooms[0],
        Some((&compiled.portals[0], 1.0)),
    );
    assert!(sealed.cutoff_hz < half.cutoff_hz && half.cutoff_hz < open.cutoff_hz);
    assert!(sealed.gain < half.gain && half.gain < open.gain);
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

#[test]
fn rejects_portal_referencing_undeclared_room() {
    let src = r#"
vehicle BadPortal {
    acoustics {
        room cab lowpass 650 Hz gain -14 dB
        portal door_1.open between exterior saloon
    }
}
"#;
    let err = compile_vbl("bad_portal.vbl", src).err().unwrap();
    match err {
        VblError::Parse(diags) => {
            assert_eq!(diags.len(), 1);
            assert_eq!(diags[0].path, "bad_portal.vbl");
            assert_eq!(diags[0].line, 5);
            assert!(diags[0].message.contains("saloon"));
        }
        other => panic!("expected diagnostic error, got {other:?}"),
    }
}
