//! Tests of the `.kyb` reader on synthetic fixtures built in code (ADR-0002: no install content).

use opts_omsi_kyb::{parse, KybError, EXTENSION};

/// A synthetic table: an index, a tab, a name, CRLF ends. The name on line 3 holds a CP1252
/// byte (0xDF) to exercise the fallback decoding.
fn fixture() -> Vec<u8> {
    let mut bytes = b"0\tZero\r\n1\tOne\r\n2\tGro".to_vec();
    bytes.push(0xDF);
    bytes.extend_from_slice(b"e\r\n10\tTen\r\n");
    bytes
}

#[test]
fn extension_constant_is_kyb() {
    assert_eq!(EXTENSION, "kyb");
}

#[test]
fn valid_minimal_file_parses_to_entries_in_order() {
    let file = parse(&fixture()).expect("synthetic fixture is valid");
    let indices: Vec<u32> = file.entries.iter().map(|e| e.index).collect();
    assert_eq!(indices, [0, 1, 2, 10]);
    let lines: Vec<usize> = file.entries.iter().map(|e| e.line).collect();
    assert_eq!(lines, [1, 2, 3, 4]);
    assert_eq!(file.get(1).expect("index 1").name, "One");
    assert_eq!(file.get(2).expect("index 2").name, "Große");
    assert!(file.get(3).is_none(), "gaps in the indices are allowed");
}

#[test]
fn ascii_only_file_parses() {
    let file = parse(b"0\tA\r\n1\tB\r\n").expect("ASCII is valid");
    assert_eq!(file.entries.len(), 2);
    assert_eq!(file.get(0).unwrap().name, "A");
}

#[test]
fn every_truncation_returns_a_result_and_does_not_panic() {
    let full = fixture();
    for cut in 0..full.len() {
        let result = parse(&full[..cut]);
        if cut == 0 {
            assert_eq!(result, Err(KybError::Empty));
        } else if !full[..cut].ends_with(b"\n") {
            assert_eq!(result, Err(KybError::Truncated), "cut at {cut}");
        } else {
            assert!(result.is_ok(), "cut at {cut} ends a line and parses");
        }
    }
}

#[test]
fn file_cut_mid_line_is_truncated() {
    let mut bytes = fixture();
    bytes.truncate(bytes.len() - 4); // keeps "10", a tab and "T" of the last line
    assert_eq!(parse(&bytes), Err(KybError::Truncated));
}

#[test]
fn empty_input_is_an_error() {
    assert_eq!(parse(b""), Err(KybError::Empty));
}

#[test]
fn utf16_byte_order_mark_is_an_encoding_error() {
    let bytes = [
        0xFF, 0xFE, b'0', 0x00, 0x09, 0x00, b'A', 0x00, b'\r', 0x00, b'\n', 0x00,
    ];
    assert_eq!(
        parse(&bytes),
        Err(KybError::Encoding {
            reason: "UTF-16 byte order mark"
        })
    );
}

#[test]
fn nul_byte_is_an_encoding_error() {
    assert_eq!(
        parse(b"0\tA\0\r\n"),
        Err(KybError::Encoding { reason: "NUL byte" })
    );
}

#[test]
fn line_without_tab_is_reported_with_its_line() {
    assert_eq!(
        parse(b"0\tA\r\n1 B\r\n"),
        Err(KybError::MissingTab { line: 2 })
    );
}

#[test]
fn non_numeric_index_is_reported_with_its_line() {
    assert_eq!(
        parse(b"0\tA\r\nx\tB\r\n"),
        Err(KybError::BadIndex { line: 2 })
    );
}

#[test]
fn empty_name_is_reported_with_its_line() {
    assert_eq!(parse(b"0\t\r\n"), Err(KybError::EmptyName { line: 1 }));
}
