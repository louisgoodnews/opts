//! Every malformed fixture is rejected with the right code at the right line and column.

use opts_script_lang::{parse, ErrorCode, ErrorCode as E};
use std::path::Path;

/// File stem, code, line and column of the first diagnostic.
const BAD: &[(&str, ErrorCode, u32, u32)] = &[
    ("assign_to_call", E::InvalidAssignTarget, 3, 5),
    ("assign_to_literal", E::InvalidAssignTarget, 3, 5),
    ("bad_character", E::UnexpectedCharacter, 3, 16),
    ("bad_escape", E::UnexpectedCharacter, 3, 13),
    ("chained_comparison", E::Unsupported, 3, 19),
    ("event_handler", E::Unsupported, 2, 6),
    ("generic_type", E::Unsupported, 2, 19),
    ("if_without_brace", E::ExpectedToken, 3, 15),
    ("leading_minus", E::NoEffect, 4, 5),
    ("match_statement", E::Unsupported, 3, 5),
    ("missing_brace", E::ExpectedToken, 5, 1),
    ("missing_expression", E::ExpectedExpression, 4, 3),
    ("missing_name", E::ExpectedToken, 1, 15),
    ("number_too_large", E::InvalidNumber, 3, 14),
    ("statement_without_effect", E::NoEffect, 3, 5),
    ("text_after_script", E::ExpectedToken, 3, 1),
    ("tick_without_ctx", E::ExpectedToken, 2, 11),
    ("too_deep", E::TooDeep, 2, 75),
    ("two_statements_one_line", E::ExpectedNewLine, 3, 16),
    ("unit_extension", E::Unsupported, 1, 1),
    ("unknown_kind", E::Unsupported, 1, 8),
    ("unterminated_string", E::UnterminatedString, 3, 11),
];

fn folder() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/bad")
}

#[test]
fn every_bad_fixture_is_rejected_at_its_line_and_column() {
    let mut wrong = Vec::new();
    for &(name, code, line, column) in BAD {
        let file = format!("{name}.script");
        let source = std::fs::read_to_string(folder().join(&file)).expect("fixture");
        match parse(&file, &source) {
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
fn the_table_lists_every_bad_fixture() {
    let mut on_disk: Vec<String> = std::fs::read_dir(folder())
        .expect("folder")
        .map(|entry| entry.expect("entry").path())
        .map(|path| {
            path.file_stem()
                .expect("stem")
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    on_disk.sort();
    let listed: Vec<&str> = BAD.iter().map(|row| row.0).collect();
    assert_eq!(on_disk, listed);
}
