//! Tests of the `.rra` reader, family dispatch, encodings and unsupported families: synthetic fixtures built in code (ADR-0002).

use opts_omsi_rra::{parse, RraError, EXTENSION};

#[test]
fn extension_constant_is_rra() {
    assert_eq!(EXTENSION, "rra");
}

#[test]
fn utf16_byte_order_mark_is_an_encoding_error() {
    let mut bytes = vec![0xFF, 0xFE];
    bytes.extend("[surface]\r\n8".encode_utf16().flat_map(u16::to_le_bytes));
    assert_eq!(
        parse(&bytes),
        Err(RraError::Encoding {
            reason: "UTF-16 byte order mark",
        })
    );
}

#[test]
fn single_byte_cp1252_text_is_an_encoding_error() {
    // 0xE4 is a CP1252 "a with umlaut" on its own: not valid UTF-8.
    let bytes = b"[surface]\r\n8\xE4".to_vec();
    assert_eq!(
        parse(&bytes),
        Err(RraError::Encoding {
            reason: "not UTF-8 text",
        })
    );
}

#[test]
fn nul_byte_is_an_encoding_error() {
    let bytes = b"[surface]\r\n8\0".to_vec();
    assert_eq!(
        parse(&bytes),
        Err(RraError::Encoding { reason: "NUL byte" })
    );
}

#[test]
fn ole2_compound_file_is_reported_as_unsupported() {
    let mut bytes = vec![0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
    bytes.resize(512, 0);
    assert!(matches!(parse(&bytes), Err(RraError::Unsupported { .. })));
}

#[test]
fn empty_and_whitespace_only_inputs_are_empty() {
    assert_eq!(parse(b""), Err(RraError::Empty));
    assert_eq!(parse(b" \r\n\t"), Err(RraError::Empty));
}
