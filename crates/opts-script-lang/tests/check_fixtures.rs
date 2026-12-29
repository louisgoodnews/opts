//! The checker: good scripts pass with their handlers and outputs, and each bad script gets its
//! code at its line and column. Acceptance A1 of the strategy is the first test.

use opts_script_lang::{check, parse, Checked, ErrorCode, Script, ScriptKind};
use std::path::Path;

fn fixture(folder: &str, name: &str) -> Script {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(folder)
        .join(name);
    let source = std::fs::read_to_string(path).expect("fixture");
    parse(name, &source).unwrap_or_else(|found| panic!("{found:?}"))
}

/// File stem, code, line and column of the first diagnostic.
const BAD: &[(&str, ErrorCode, u32, u32)] = &[
    ("arity", ErrorCode::ArgumentMismatch, 3, 5),
    ("condition_not_bool", ErrorCode::TypeMismatch, 3, 8),
    ("duplicate_let", ErrorCode::DuplicateName, 4, 9),
    ("not_an_output", ErrorCode::NotAnOutput, 3, 10),
    ("not_owned", ErrorCode::NotOwned, 3, 10),
    ("unit_mismatch", ErrorCode::TypeMismatch, 3, 22),
    ("unknown_member", ErrorCode::UnknownMember, 3, 16),
    ("unknown_name", ErrorCode::UnknownName, 3, 11),
    ("unknown_type", ErrorCode::UnknownType, 3, 16),
];

#[test]
fn acceptance_a1_lamp_checks_and_lists_its_handlers() {
    let script = fixture("good", "object_lamp.script");
    let checked = check("object_lamp.script", &script).expect("clean");
    assert_eq!(
        checked,
        Checked {
            kind: ScriptKind::Object,
            name: "lamp".to_string(),
            handlers: vec!["spawn".to_string(), "tick".to_string()],
            outputs: vec!["lit".to_string()],
        }
    );
}

#[test]
fn good_scripts_pass_under_their_own_kind() {
    let cases = [
        (
            "person_loop.script",
            ScriptKind::Person,
            vec!["tick"],
            vec![],
        ),
        (
            "vehicle_limit.script",
            ScriptKind::Vehicle,
            vec!["tick"],
            vec!["throttle"],
        ),
    ];
    for (name, kind, handlers, outputs) in cases {
        let script = fixture("good", name);
        assert_eq!(script.kind, kind, "{name}");
        let checked = check(name, &script).unwrap_or_else(|found| panic!("{name}: {found:?}"));
        assert_eq!(checked.handlers, handlers, "{name}");
        assert_eq!(checked.outputs, outputs, "{name}");
    }
}

#[test]
fn vehicle_script_declared_as_object_is_rejected_by_ownership() {
    let mut script = fixture("good", "vehicle_limit.script");
    script.kind = ScriptKind::Object;
    let found = check("vehicle_limit.script", &script).expect_err("rejected");
    assert!(
        found.iter().all(|d| d.code == ErrorCode::NotOwned),
        "{found:?}"
    );
    assert!(
        found.iter().any(|d| d.message.contains("`board_next`")),
        "{found:?}"
    );
}

#[test]
fn int_literal_is_rejected_where_float_is_required() {
    let src = "\
script vehicle \"strict_float\" {
  let x: float = 2
}
";
    let script = parse("strict_float.script", src).expect("parse");
    let found = check("strict_float.script", &script).expect_err("must reject int in float slot");
    assert_eq!(found[0].code, ErrorCode::TypeMismatch);
    assert!(
        found[0].message.contains("2.0"),
        "expected float-literal hint, got: {}",
        found[0].message
    );
}

#[test]
fn every_bad_check_fixture_gets_its_code_at_its_position() {
    let mut wrong = Vec::new();
    for &(name, code, line, column) in BAD {
        let file = format!("{name}.script");
        let script = fixture("check", &file);
        match check(&file, &script) {
            Ok(_) => wrong.push(format!("{name}: accepted")),
            Err(found) => {
                let d = &found[0];
                if (d.code, d.line, d.column, d.file.as_str()) != (code, line, column, &file) {
                    wrong.push(format!("{name}: expected {code} {line}:{column}, got {d}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_table_lists_every_bad_check_fixture() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/check");
    let mut on_disk: Vec<String> = std::fs::read_dir(folder)
        .expect("folder")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .map(|file| file.trim_end_matches(".script").to_string())
        .collect();
    on_disk.sort();
    let mut listed: Vec<String> = BAD.iter().map(|row| row.0.to_string()).collect();
    listed.sort();
    assert_eq!(on_disk, listed);
}
