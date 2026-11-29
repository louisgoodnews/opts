//! Error cases of the `.xsli` reader: encoding, markup, and values that are not a spline project.

mod common;

use common::fixture;
use opts_omsi_xsli::{parse, XsliError};

#[test]
fn utf16_with_byte_order_mark_is_an_encoding_error() {
    let mut bytes = vec![0xFF, 0xFE];
    for unit in "<SplineProject />".encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    assert!(matches!(parse(&bytes), Err(XsliError::Encoding { .. })));
}

#[test]
fn single_byte_text_is_an_encoding_error() {
    // 0xE4 is a Windows-1252 umlaut; it is not valid UTF-8 on its own.
    let mut bytes = fixture().into_bytes();
    let at = bytes
        .windows(4)
        .position(|w| w == b"Demo")
        .expect("name present");
    bytes[at] = 0xE4;
    assert!(matches!(
        parse(&bytes),
        Err(XsliError::Encoding {
            reason: "not UTF-8"
        })
    ));
}

#[test]
fn nul_byte_is_an_encoding_error() {
    assert!(matches!(
        parse(b"<SplineProject>\0</SplineProject>"),
        Err(XsliError::Encoding { .. })
    ));
}

#[test]
fn empty_input_is_unexpected_end() {
    assert_eq!(parse(b""), Err(XsliError::UnexpectedEnd));
}

#[test]
fn other_root_element_is_wrong_root() {
    let err = parse(b"<Other />").unwrap_err();
    assert!(matches!(err, XsliError::WrongRoot { ref found } if found == "Other"));
}

#[test]
fn missing_required_element_is_named() {
    let text = fixture().replace("<IndexId>3</IndexId>", "");
    let err = parse(text.as_bytes()).unwrap_err();
    assert!(matches!(
        err,
        XsliError::MissingElement {
            element: "IndexId",
            ..
        }
    ));
}

#[test]
fn flag_that_is_not_a_boolean_is_a_bad_value() {
    let text = fixture().replace(
        "<UnsavedChanges>false</UnsavedChanges>",
        "<UnsavedChanges>maybe</UnsavedChanges>",
    );
    let err = parse(text.as_bytes()).unwrap_err();
    assert!(matches!(
        err,
        XsliError::BadValue {
            element: "UnsavedChanges",
            ..
        }
    ));
}

#[test]
fn comment_is_reported_as_unsupported() {
    let text = fixture().replace("<IndexId>3</IndexId>", "<!-- note --><IndexId>3</IndexId>");
    assert!(matches!(
        parse(text.as_bytes()),
        Err(XsliError::Unsupported { .. })
    ));
}

#[test]
fn mismatched_end_tag_is_malformed() {
    let err = parse(b"<SplineProject><IndexId>1</Other></SplineProject>").unwrap_err();
    assert!(matches!(err, XsliError::Malformed { .. }));
}
