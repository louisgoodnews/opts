//! Tests of the `.amf` reader on truncated and malformed input. Each error is a typed value,
//! and none of the inputs panics.

mod common;

use common::fixture;
use opts_omsi_amf::{parse, AmfError};

#[test]
fn truncated_before_the_uninstall_end_is_an_error() {
    let text = fixture();
    let cut = text
        .find("[uninstall_end]")
        .expect("fixture has the marker");
    assert_eq!(
        parse(&text.as_bytes()[..cut]),
        Err(AmfError::UnclosedSection {
            keyword: "uninstall",
            line: 9,
        })
    );
}

#[test]
fn truncated_inside_a_keyword_line_is_an_error_and_does_not_panic() {
    let text = fixture();
    let cut = text.find("[uninstall]").expect("fixture has the keyword") + 6;
    assert_eq!(
        parse(&text.as_bytes()[..cut]),
        Err(AmfError::UnterminatedKeyword { line: 9 })
    );
}

#[test]
fn truncated_in_the_header_is_an_error() {
    let text = fixture();
    let cut = text.find("MINOR").expect("fixture has MINOR") + 2;
    assert_eq!(
        parse(&text.as_bytes()[..cut]),
        Err(AmfError::MalformedHeaderLine { line: 3 })
    );
}

#[test]
fn missing_uninstall_block_is_an_error() {
    let text = fixture();
    let cut = text.find("[uninstall]").expect("fixture has the keyword");
    assert_eq!(
        parse(&text.as_bytes()[..cut]),
        Err(AmfError::MissingUninstall)
    );
}

#[test]
fn missing_header_key_is_an_error() {
    let text = fixture().replacen("ID=900001\r\n", "", 1);
    assert_eq!(
        parse(text.as_bytes()),
        Err(AmfError::MissingHeaderKey { key: "ID" })
    );
}

#[test]
fn bad_header_value_is_an_error() {
    let text = fixture().replacen("BETA=False", "BETA=Maybe", 1);
    assert_eq!(
        parse(text.as_bytes()),
        Err(AmfError::BadHeaderValue {
            key: "BETA",
            line: 5,
        })
    );
}

#[test]
fn duplicate_header_key_is_an_error() {
    let text = fixture().replacen("MAJOR=1", "MAJOR=1\r\nMAJOR=2", 1);
    assert_eq!(
        parse(text.as_bytes()),
        Err(AmfError::DuplicateHeaderKey {
            key: "MAJOR",
            line: 3,
        })
    );
}

#[test]
fn unknown_keyword_is_an_error() {
    let text = fixture().replacen("[feedback]", "[extras]", 1);
    assert_eq!(
        parse(text.as_bytes()),
        Err(AmfError::UnknownKeyword {
            keyword: "extras".to_string(),
            line: 13,
        })
    );
}

#[test]
fn end_marker_without_opening_keyword_is_an_error() {
    let text = fixture().replacen("[requires]\r\n900002\r\n", "", 1);
    assert_eq!(
        parse(text.as_bytes()),
        Err(AmfError::EndWithoutStart { line: 6 })
    );
}
