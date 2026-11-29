//! Encoding and empty-input errors: a wrong encoding is an error, never a panic.

use opts_omsi_html::{parse, HtmlError};

#[test]
fn single_byte_accents_are_a_wrong_encoding_error() {
    // 0xE9 is "e acute" in CP1252 or ISO-8859-1; on its own it is not UTF-8.
    let bytes = b"<html><body>caf\xE9</body></html>";
    assert_eq!(
        parse(bytes),
        Err(HtmlError::Encoding {
            reason: "not UTF-8 (single-byte text such as CP1252 or ISO-8859-1)"
        })
    );
}

#[test]
fn nul_bytes_without_a_mark_are_a_wrong_encoding_error() {
    let mut bytes = Vec::new();
    for u in "<html></html>".encode_utf16() {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    assert_eq!(
        parse(&bytes),
        Err(HtmlError::Encoding {
            reason: "NUL byte without a UTF-16 byte order mark"
        })
    );
}

#[test]
fn odd_length_utf16_is_a_wrong_encoding_error() {
    let mut bytes = vec![0xFF, 0xFE];
    for u in "<html></html>".encode_utf16() {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    bytes.push(0x3C);
    assert!(matches!(parse(&bytes), Err(HtmlError::Encoding { .. })));
}

#[test]
fn empty_and_whitespace_only_inputs_are_empty() {
    assert_eq!(parse(b""), Err(HtmlError::Empty));
    assert_eq!(parse(b" \r\n\t"), Err(HtmlError::Empty));
}

#[test]
fn text_without_any_element_is_no_element() {
    assert_eq!(parse(b"plain words only"), Err(HtmlError::NoElement));
}
