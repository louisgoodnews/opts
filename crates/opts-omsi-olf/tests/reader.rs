//! Tests for the `.olf` reader. All fixtures are synthetic and built in the test.

use opts_omsi_olf::{decode_text, parse, OlfError};

/// Encodes text as UTF-16LE with a BOM.
fn utf16le_bom(text: &str) -> Vec<u8> {
    let mut out = vec![0xFF, 0xFE];
    for unit in text.encode_utf16() {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out
}

const SAMPLE: &str =
    "TST\tEXTRA\r\nKEY_ONE\tfirst value\r\n'a comment\r\n\r\nKEY_TWO\tx\ty\r\nNOTAB\r\n";

#[test]
fn parses_minimal_utf16_file() {
    let file = parse(&utf16le_bom(SAMPLE)).expect("valid UTF-16 fixture parses");
    assert_eq!(file.language_code, "TST");
    assert_eq!(file.header_fields, vec!["EXTRA".to_owned()]);
    assert_eq!(file.comment_lines, 1);
    assert_eq!(file.rows.len(), 3);
    assert_eq!(file.rows[0].line, 2);
    assert_eq!(file.rows[0].key, "KEY_ONE");
    assert_eq!(file.rows[0].values, vec!["first value".to_owned()]);
    assert_eq!(file.rows[1].line, 5);
    assert_eq!(file.rows[1].values, vec!["x".to_owned(), "y".to_owned()]);
    assert_eq!(file.rows[2].key, "NOTAB");
    assert!(file.rows[2].values.is_empty());
}

#[test]
fn parses_utf8_without_bom_with_lf_endings() {
    let file = parse(b"TST\nK\tv\n").expect("UTF-8 fixture parses");
    assert_eq!(file.language_code, "TST");
    assert!(file.header_fields.is_empty());
    assert_eq!(file.rows.len(), 1);
    assert_eq!(file.rows[0].values, vec!["v".to_owned()]);
}

#[test]
fn strips_utf8_bom() {
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(b"TST\nK\tv\n");
    let file = parse(&bytes).expect("UTF-8 BOM fixture parses");
    assert_eq!(file.language_code, "TST");
}

#[test]
fn falls_back_to_cp1252_for_high_bytes() {
    // 0xE9 is a Latin-1 "e with acute"; the bytes are not valid UTF-8.
    let file = parse(b"TST\r\nK\tcaf\xE9\r\n").expect("CP1252 fixture parses");
    assert_eq!(file.rows[0].values, vec!["caf\u{e9}".to_owned()]);
}

#[test]
fn every_prefix_of_a_valid_file_is_handled_without_panic() {
    let utf16 = utf16le_bom(SAMPLE);
    for n in 0..=utf16.len() {
        let _ = parse(&utf16[..n]);
    }
    let utf8 = SAMPLE.as_bytes();
    for n in 0..=utf8.len() {
        let _ = parse(&utf8[..n]);
    }
}

#[test]
fn truncated_utf16_returns_error() {
    let mut bytes = utf16le_bom(SAMPLE);
    bytes.pop();
    assert_eq!(
        parse(&bytes),
        Err(OlfError::Truncated {
            byte_len: bytes.len() - 2
        })
    );
}

#[test]
fn file_cut_after_bom_is_missing_header() {
    let bytes = [0xFF, 0xFE];
    assert_eq!(
        parse(&bytes),
        Err(OlfError::MissingLanguageCode { line: 0 })
    );
}

#[test]
fn unpaired_surrogate_is_encoding_error() {
    // High surrogate 0xD800 followed by a plain 'A' instead of a low surrogate.
    let bytes = [0xFF, 0xFE, 0x00, 0xD8, 0x41, 0x00];
    assert_eq!(
        decode_text(&bytes),
        Err(OlfError::Encoding {
            offset: 2,
            reason: "unpaired high surrogate",
        })
    );
}

#[test]
fn undefined_cp1252_byte_is_encoding_error() {
    // 0x81 is not defined in Windows-1252 and the bytes are not valid UTF-8.
    assert!(matches!(
        parse(b"TST\tx\x81\n"),
        Err(OlfError::Encoding { offset: 5, .. })
    ));
}

#[test]
fn control_character_is_binary_content_error() {
    assert!(matches!(
        parse(b"TST\nK\t\x00\n"),
        Err(OlfError::BinaryContent { .. })
    ));
}

#[test]
fn missing_or_lowercase_header_is_error() {
    assert_eq!(
        parse(b"'only a comment\r\n"),
        Err(OlfError::MissingLanguageCode { line: 0 })
    );
    assert_eq!(
        parse(b"tst\nK\tv\n"),
        Err(OlfError::MissingLanguageCode { line: 1 })
    );
    assert_eq!(parse(b""), Err(OlfError::MissingLanguageCode { line: 0 }));
}
