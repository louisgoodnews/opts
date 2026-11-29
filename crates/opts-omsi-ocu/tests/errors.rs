//! Errors of the `.ocu` reader on synthetic fixtures built in code (ADR-0002). A truncated file
//! is an error, never a panic.

mod common;

use common::{crlf, fixture};
use opts_omsi_ocu::{parse, OcuError};

#[test]
fn truncated_inside_a_keyword_line_is_an_error_not_a_panic() {
    let mut cut = crlf(&["[valid]", "20000101", "20991231"]);
    cut.extend_from_slice(b"[line");
    assert_eq!(parse(&cut), Err(OcuError::UnterminatedKeyword { line: 4 }));
}

#[test]
fn truncated_inside_a_list_is_an_error() {
    let bytes = crlf(&["[number_tour]", "3010\tTour one"]);
    assert_eq!(
        parse(&bytes),
        Err(OcuError::UnterminatedList {
            keyword: "number_tour".into(),
            line: 1
        })
    );
}

#[test]
fn truncated_date_is_a_bad_value() {
    let bytes = crlf(&["[valid]", "20000101", "2099"]);
    assert!(matches!(
        parse(&bytes),
        Err(OcuError::BadValue { keyword, line: 1, .. }) if keyword == "valid"
    ));
}

#[test]
fn a_fixture_cut_before_its_last_end_marker_is_an_error() {
    let mut bytes = fixture();
    bytes.truncate(bytes.len() - 7);
    assert!(parse(&bytes).is_err());
}

#[test]
fn utf16_byte_order_mark_is_an_encoding_error() {
    let mut bytes = vec![0xFF, 0xFE];
    for unit in "[valid]\r\n".encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    assert_eq!(
        parse(&bytes),
        Err(OcuError::Encoding {
            reason: "UTF-16 byte order mark"
        })
    );
}

#[test]
fn nul_bytes_are_an_encoding_error() {
    let bytes = b"[valid]\r\n\0\0\r\n".to_vec();
    assert_eq!(
        parse(&bytes),
        Err(OcuError::Encoding { reason: "NUL byte" })
    );
}

#[test]
fn empty_and_keywordless_input_are_errors() {
    assert_eq!(parse(b"  \r\n"), Err(OcuError::Empty));
    assert_eq!(parse(b"just text\r\n"), Err(OcuError::NoKeyword));
}

#[test]
fn number_tour_row_without_tab_is_a_bad_value() {
    let bytes = crlf(&["[number_tour]", "3010 Tour one", "[end]"]);
    assert!(matches!(parse(&bytes), Err(OcuError::BadValue { .. })));
}

#[test]
fn non_numeric_fleet_number_is_a_bad_value() {
    let bytes = crlf(&["[number_tour]", "30x0\tTour one", "[end]"]);
    assert!(matches!(parse(&bytes), Err(OcuError::BadValue { .. })));
}

#[test]
fn preference_factor_must_be_a_decimal() {
    let bytes = crlf(&["[types_prefered]", "high", "a.bus", "[end]"]);
    assert!(matches!(parse(&bytes), Err(OcuError::BadValue { .. })));
}
