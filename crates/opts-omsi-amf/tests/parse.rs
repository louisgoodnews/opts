//! Tests of the `.amf` reader: the valid shapes and the encodings.

mod common;

use common::fixture;
use opts_omsi_amf::{parse, AmfError, AmfHeader, EXTENSION};

#[test]
fn extension_constant_is_amf() {
    assert_eq!(EXTENSION, "amf");
}

#[test]
fn valid_minimal_file_parses_to_typed_values() {
    let file = parse(fixture().as_bytes()).expect("synthetic fixture is valid");
    assert_eq!(
        file.header,
        AmfHeader {
            id: 900_001,
            major: 1,
            minor: 2,
            revision: 0,
            beta: false,
        }
    );
    assert!(file.extra_header.is_empty());
    assert_eq!(file.requires, ["900002"]);
    assert_eq!(
        file.uninstall,
        ["\\Synthetic\\alpha.txt", "\\Synthetic\\beta.txt"]
    );
    assert_eq!(file.feedback, Some(vec!["Synthetic note".to_string()]));
}

#[test]
fn absent_requires_and_feedback_are_empty_and_none() {
    let text = concat!(
        "ID=1\r\nMAJOR=0\r\nMINOR=0\r\nREVISION=0\r\nBETA=True\r\n",
        "[uninstall]\r\n\\x.txt\r\n[uninstall_end]\r\n",
    );
    let file = parse(text.as_bytes()).expect("valid");
    assert!(file.requires.is_empty());
    assert_eq!(file.feedback, None);
    assert!(file.header.beta);
}

#[test]
fn unknown_header_key_is_kept_as_written() {
    let text = fixture().replacen("BETA=False", "BETA=False\r\nNOTE=kept", 1);
    let file = parse(text.as_bytes()).expect("valid");
    assert_eq!(
        file.extra_header,
        [("NOTE".to_string(), "kept".to_string())]
    );
}

#[test]
fn every_prefix_of_the_fixture_is_handled_without_panic() {
    let bytes = fixture().into_bytes();
    for cut in 0..=bytes.len() {
        let _ = parse(&bytes[..cut]);
    }
}

#[test]
fn utf16_byte_order_mark_is_an_encoding_error() {
    let mut bytes = vec![0xFF, 0xFE];
    bytes.extend(fixture().bytes().flat_map(|b| [b, 0]));
    assert_eq!(
        parse(&bytes),
        Err(AmfError::Encoding {
            reason: "UTF-16 byte order mark"
        })
    );
}

#[test]
fn nul_bytes_without_a_mark_are_an_encoding_error() {
    let mut bytes = fixture().into_bytes();
    bytes.push(0);
    assert_eq!(
        parse(&bytes),
        Err(AmfError::Encoding { reason: "NUL byte" })
    );
}

#[test]
fn cp1252_byte_in_feedback_decodes_to_text() {
    let mut bytes = fixture().into_bytes();
    // 0xE4 is "ä" in CP1252 and is not valid UTF-8 on its own.
    let at = fixture()
        .find("Synthetic note")
        .expect("fixture has the note");
    bytes[at] = 0xE4;
    let file = parse(&bytes).expect("CP1252 is a valid encoding for this format");
    assert_eq!(file.feedback, Some(vec!["\u{e4}ynthetic note".to_string()]));
}

#[test]
fn empty_input_is_an_error() {
    assert_eq!(parse(b""), Err(AmfError::Empty));
    assert_eq!(parse(b" \r\n\t\r\n"), Err(AmfError::Empty));
}
