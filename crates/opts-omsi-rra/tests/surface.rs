//! Tests of the `.rra` reader, keyword-text family: synthetic fixtures built in code (ADR-0002).

use opts_omsi_rra::{parse, RraError, RraFile};

/// A synthetic keyword-text file in the installed layout: blank lines, one indented comment,
/// a blank line, `[surface]`, and one integer value. No final line break.
fn surface_fixture() -> Vec<u8> {
    "\r\n SYNTHETIC COMMENT\r\n\r\n[surface]\r\n8"
        .as_bytes()
        .to_vec()
}

#[test]
fn valid_minimal_surface_file_parses() {
    let RraFile::Surface(file) = parse(&surface_fixture()).expect("fixture is valid") else {
        panic!("keyword text must parse as the surface family");
    };
    assert_eq!(file.value, 8);
    assert_eq!(file.line, 4);
    assert_eq!(file.comment_lines, 1);
}

#[test]
fn utf8_bom_is_stripped_before_the_keyword() {
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(&surface_fixture());
    let RraFile::Surface(file) = parse(&bytes).expect("BOM is allowed") else {
        panic!("expected surface family");
    };
    assert_eq!(file.value, 8);
}

#[test]
fn every_truncation_of_the_surface_file_is_an_error_not_a_panic() {
    let bytes = surface_fixture();
    for n in 0..bytes.len() {
        assert!(
            parse(&bytes[..n]).is_err(),
            "a prefix of {n} bytes must not parse"
        );
    }
    assert!(parse(&bytes).is_ok());
}

#[test]
fn surface_file_without_its_value_is_missing_value() {
    assert_eq!(parse(b"[surface]\r\n"), Err(RraError::MissingValue));
}

#[test]
fn surface_file_with_another_keyword_is_rejected() {
    let err = parse(b"[surfce]\r\n8").unwrap_err();
    assert!(matches!(err, RraError::Text { line: 1, .. }), "got {err:?}");
}

#[test]
fn surface_file_with_two_values_is_rejected() {
    let err = parse(b"[surface]\r\n8\r\n9").unwrap_err();
    assert!(matches!(err, RraError::Text { line: 3, .. }), "got {err:?}");
}

#[test]
fn surface_value_that_is_not_an_integer_is_rejected() {
    let err = parse(b"[surface]\r\nhigh").unwrap_err();
    assert!(matches!(err, RraError::Text { line: 2, .. }), "got {err:?}");
}
