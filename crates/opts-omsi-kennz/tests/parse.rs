//! Tests of the `.kennz` reader on synthetic fixtures built in code (ADR-0002: no install content).

use opts_omsi_kennz::{parse, Brace, KennzError, EXTENSION};

/// One synthetic record in the sample's layout: marker, two-letter code, brace, two spaces,
/// number, one space, letter code. The letters and digits are invented.
fn record(code: &str, brace: u8, number: &str, letters: &str) -> Vec<u8> {
    let mut line = vec![0x80];
    line.extend_from_slice(code.as_bytes());
    line.push(brace);
    line.extend_from_slice(b"  ");
    line.extend_from_slice(number.as_bytes());
    line.push(b' ');
    line.extend_from_slice(letters.as_bytes());
    line
}

/// A three-record synthetic file: CRLF ends, and no line end after the last record, as in the
/// installed sample.
fn fixture() -> Vec<u8> {
    let mut out = Vec::new();
    out.extend(record("AB", b'{', "7", "Q"));
    out.extend_from_slice(b"\r\n");
    out.extend(record("XY", b'}', "42", "ZW"));
    out.extend_from_slice(b"\r\n");
    out.extend(record("MN", b'{', "123", "K"));
    out
}

#[test]
fn extension_constant_is_kennz() {
    assert_eq!(EXTENSION, "kennz");
}

#[test]
fn valid_minimal_file_parses_to_typed_records_in_order() {
    let file = parse(&fixture()).expect("synthetic fixture is valid");
    assert_eq!(file.records.len(), 3);

    let first = &file.records[0];
    assert_eq!(first.line, 1);
    assert_eq!(first.code, "AB");
    assert_eq!(first.brace, Brace::Open);
    assert_eq!(first.number, 7);
    assert_eq!(first.suffix, "Q");

    let second = &file.records[1];
    assert_eq!(second.line, 2);
    assert_eq!(second.brace, Brace::Close);
    assert_eq!(second.number, 42);
    assert_eq!(second.suffix, "ZW");

    let last = &file.records[2];
    assert_eq!(
        last.line, 3,
        "a final line without a line end is still a record"
    );
    assert_eq!(last.number, 123);
}

#[test]
fn bare_lf_and_crlf_both_end_a_record() {
    let lf = fixture()
        .into_iter()
        .filter(|b| *b != b'\r')
        .collect::<Vec<u8>>();
    assert_eq!(parse(&lf), parse(&fixture()));
}

#[test]
fn a_cut_inside_a_record_is_an_error_and_never_panics() {
    let full = fixture();
    // Every prefix of the fixture: none may panic.
    for cut in 0..full.len() {
        let result = parse(&full[..cut]);
        if result.is_ok() {
            continue;
        }
        assert!(matches!(
            result,
            Err(KennzError::Record { .. }) | Err(KennzError::Empty)
        ));
    }
    // Record 1 is 9 bytes plus CRLF (11 bytes); cut at byte 20 leaves record 2 with 9 of its 11
    // bytes, which ends before its letter code.
    let err = parse(&full[..20]).expect_err("a record cut short is an error");
    assert!(matches!(err, KennzError::Record { line: 2, .. }));
}

#[test]
fn a_cut_at_a_record_boundary_parses_because_the_format_has_no_end_marker() {
    let full = fixture();
    let boundary = full
        .windows(2)
        .position(|w| w == b"\r\n")
        .expect("fixture has a line end")
        + 2;
    let file = parse(&full[..boundary]).expect("one whole record, then a line end");
    assert_eq!(file.records.len(), 1);
}

#[test]
fn a_utf16_byte_order_mark_is_an_encoding_error() {
    let mut bytes = vec![0xFF, 0xFE];
    bytes.extend(fixture().iter().flat_map(|b| [*b, 0]));
    assert_eq!(
        parse(&bytes),
        Err(KennzError::Encoding {
            line: 1,
            reason: "UTF-16 byte order mark"
        })
    );
}

#[test]
fn a_single_byte_outside_printable_ascii_after_the_marker_is_an_encoding_error() {
    // 0xE9 is "e acute" in CP1252; the record format allows printable ASCII only after the marker.
    let mut bytes = record("AB", b'{', "7", "Q");
    bytes[6] = 0xE9;
    assert!(matches!(
        parse(&bytes),
        Err(KennzError::Encoding { line: 1, .. })
    ));
}

#[test]
fn a_line_without_the_marker_is_an_error() {
    let mut bytes = record("AB", b'{', "7", "Q");
    bytes[0] = b'A';
    assert!(matches!(
        parse(&bytes),
        Err(KennzError::Record { line: 1, .. })
    ));
}

#[test]
fn empty_and_whitespace_only_input_is_an_error() {
    assert_eq!(parse(b""), Err(KennzError::Empty));
    assert_eq!(parse(b" \r\n\t"), Err(KennzError::Empty));
}
