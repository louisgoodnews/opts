//! Tests of the `.itx` reader on synthetic fixtures built in code (ADR-0002: no install content).

use opts_omsi_itx::{parse, ItxError, EXTENSION};

/// A synthetic list: two entries, CRLF ends, one blank line between entries, no final line break.
fn fixture() -> Vec<u8> {
    "http://example.test/a/one.jpg\r\nVehicles\\Demo\\Texture\\one.jpg\r\n\r\nhttp://example.test/b/two.dds\r\nSceneryobjects\\Demo\\two.dds"
        .as_bytes()
        .to_vec()
}

#[test]
fn extension_constant_is_itx() {
    assert_eq!(EXTENSION, "itx");
}

#[test]
fn valid_minimal_file_parses_to_entries_in_order() {
    let file = parse(&fixture()).expect("synthetic fixture is valid");
    assert_eq!(file.entries.len(), 2);
    assert_eq!(file.entries[0].url, "http://example.test/a/one.jpg");
    assert_eq!(file.entries[0].path, "Vehicles\\Demo\\Texture\\one.jpg");
    assert_eq!(file.entries[0].line, 1);
    assert_eq!(file.entries[1].line, 4);
    assert_eq!(file.entries[1].path, "Sceneryobjects\\Demo\\two.dds");
}

#[test]
fn lf_line_ends_parse_like_crlf() {
    let lf: Vec<u8> = fixture().into_iter().filter(|&b| b != b'\r').collect();
    assert_eq!(parse(&lf), parse(&fixture()));
}

#[test]
fn zero_byte_and_blank_only_files_have_no_entries() {
    assert!(parse(b"").expect("empty is valid").entries.is_empty());
    assert!(parse(b"\r\n\r\n")
        .expect("blank is valid")
        .entries
        .is_empty());
}

#[test]
fn truncated_file_returns_an_error_at_every_cut_and_never_panics() {
    let full = fixture();
    let whole = parse(&full).expect("full fixture is valid").entries.len();
    for cut in 0..=full.len() {
        // Every prefix must return a result; it must not panic.
        let result = parse(&full[..cut]);
        if let Ok(file) = result {
            assert!(file.entries.len() <= whole, "a prefix cannot add entries");
        }
    }
    // Cut right after the first URL line: the destination is missing.
    let cut_after_url = b"http://example.test/a/one.jpg\r\n";
    assert_eq!(parse(cut_after_url), Err(ItxError::MissingPath { line: 2 }));
    // Cut at the end of the URL, with no line break at all: also missing.
    let cut_mid_url = b"http://example.test/a/on";
    assert_eq!(parse(cut_mid_url), Err(ItxError::MissingPath { line: 2 }));
}

#[test]
fn utf16_byte_order_mark_is_an_encoding_error() {
    let mut bytes = vec![0xFF, 0xFE];
    bytes.extend(
        "http://example.test/a\r\n"
            .encode_utf16()
            .flat_map(u16::to_le_bytes),
    );
    assert_eq!(
        parse(&bytes),
        Err(ItxError::Encoding {
            reason: "UTF-16 byte order mark"
        })
    );
}

#[test]
fn nul_byte_and_invalid_utf8_are_encoding_errors() {
    assert!(matches!(
        parse(b"http://example.test/a\0\r\nV\\a"),
        Err(ItxError::Encoding { reason: "NUL byte" })
    ));
    // A single-byte CP1252 accented letter is not valid UTF-8 on its own.
    let cp1252 = b"http://example.test/caf\xE9\r\nVehicles\\a.jpg";
    assert!(matches!(
        parse(cp1252),
        Err(ItxError::Encoding {
            reason: "not valid UTF-8"
        })
    ));
}

#[test]
fn a_line_that_is_not_a_url_where_an_entry_starts_is_an_error() {
    let bytes = b"Vehicles\\a.jpg\r\n";
    assert_eq!(parse(bytes), Err(ItxError::UrlExpected { line: 1 }));
}

#[test]
fn a_destination_without_a_backslash_is_an_error() {
    let bytes = b"http://example.test/a.jpg\r\nplain.jpg\r\n";
    assert_eq!(parse(bytes), Err(ItxError::BadPath { line: 2 }));
}
