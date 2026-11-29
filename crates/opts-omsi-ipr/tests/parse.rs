//! Tests of the `.ipr` reader on synthetic fixtures built in code (ADR-0002: no install content).

use opts_omsi_ipr::{parse, HttpDate, IprError, Weekday, EXTENSION};

/// A synthetic file: a leading blank pair, two records separated by a blank line, CRLF ends,
/// and no final line break, as the installed files have a final break but tests may not.
fn fixture() -> Vec<u8> {
    "\r\n\r\nMon, 23 Jul 2018 17:49:43 GMT\r\n\r\nSat, 13 Apr 2013 09:58:16 GMT\r\n\r\n"
        .as_bytes()
        .to_vec()
}

#[test]
fn extension_constant_is_ipr() {
    assert_eq!(EXTENSION, "ipr");
}

#[test]
fn valid_minimal_file_parses_to_typed_dates_with_line_numbers() {
    let file = parse(&fixture()).expect("synthetic fixture is valid");
    assert_eq!(file.records.len(), 2);
    let first = file.records[0];
    assert_eq!(first.line, 3);
    assert_eq!(
        first.date,
        HttpDate {
            weekday: Weekday::Mon,
            day: 23,
            month: 7,
            year: 2018,
            hour: 17,
            minute: 49,
            second: 43,
        }
    );
    assert_eq!(file.records[1].line, 5);
    assert_eq!(file.records[1].date.weekday, Weekday::Sat);
}

#[test]
fn empty_and_whitespace_only_files_have_no_records() {
    assert!(parse(b"").expect("empty is valid").records.is_empty());
    assert!(parse(b"\r\n\r\n")
        .expect("blank lines are valid")
        .records
        .is_empty());
}

#[test]
fn lf_line_ends_and_a_utf8_bom_are_accepted() {
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(b"Mon, 23 Jul 2018 17:49:43 GMT\nMon, 23 Jul 2018 17:49:44 GMT");
    let file = parse(&bytes).expect("LF and BOM are accepted");
    assert_eq!(file.records.len(), 2);
    assert_eq!(file.records[1].line, 2);
}

#[test]
fn truncated_date_line_returns_an_error_and_does_not_panic() {
    let bytes = fixture();
    let cut = bytes
        .windows(2)
        .position(|w| w == b"23")
        .expect("fixture has the day")
        + 3;
    let err = parse(&bytes[..cut]).expect_err("a cut date line is not a date");
    assert!(
        matches!(err, IprError::MalformedDate { line: 3, .. }),
        "{err:?}"
    );
}

#[test]
fn every_prefix_of_the_fixture_parses_or_errors_without_panicking() {
    let bytes = fixture();
    for cut in 0..=bytes.len() {
        let _ = parse(&bytes[..cut]);
    }
}

#[test]
fn utf16_byte_order_mark_is_an_encoding_error() {
    let mut bytes = vec![0xFF, 0xFE];
    bytes.extend(
        "Mon, 23 Jul 2018 17:49:43 GMT"
            .encode_utf16()
            .flat_map(u16::to_le_bytes),
    );
    assert!(matches!(parse(&bytes), Err(IprError::Encoding { .. })));
}

#[test]
fn nul_byte_is_an_encoding_error() {
    let bytes = b"Mon, 23 Jul 2018 17:49:43 GMT\0\r\n";
    assert!(matches!(
        parse(bytes),
        Err(IprError::Encoding { reason: "NUL byte" })
    ));
}

#[test]
fn invalid_utf8_is_an_encoding_error() {
    let bytes = b"Mon, 23 Jul 2018 17:49:43 GMT\xFF";
    assert!(matches!(parse(bytes), Err(IprError::Encoding { .. })));
}

#[test]
fn impossible_calendar_values_are_malformed_dates() {
    let cases = [
        (
            "Fri, 30 Feb 2018 17:49:43 GMT",
            "the day does not exist in that month",
        ),
        (
            "Thu, 29 Feb 2018 17:49:43 GMT",
            "the day does not exist in that month",
        ),
        ("Mon, 23 Jul 2018 24:49:43 GMT", "the time is out of range"),
        ("Mon, 23 Jul 2018 17:49:43 PST", "the zone is not GMT"),
        (
            "Tue, 23 Jul 2018 17:49:43 GMT",
            "the weekday does not match the calendar date",
        ),
        (
            "Mon, 23 Foo 2018 17:49:43 GMT",
            "the month is not a three-letter English name",
        ),
        ("Mon, 23 Jul 18 17:49:43 GMT", "the year is not four digits"),
        ("Mon, 23 Jul 2018 17:49 GMT", "the time is not HH:MM:SS"),
        ("Mon, 23 Jul 2018 17-49-43 GMT", "the time is not HH:MM:SS"),
        (
            "Mon, 23 Jul 2018  17:49:43 GMT",
            "expected six fields separated by single spaces",
        ),
    ];
    for (line, reason) in cases {
        match parse(line.as_bytes()) {
            Err(IprError::MalformedDate {
                line: 1,
                reason: got,
            }) => {
                assert_eq!(got, reason, "for {line:?}");
            }
            other => panic!("{line:?} should be a malformed date, got {other:?}"),
        }
    }
}

#[test]
fn leap_day_in_a_leap_year_is_accepted() {
    // 29 Feb 2016 was a Monday.
    let file = parse(b"Mon, 29 Feb 2016 00:00:00 GMT").expect("leap day exists");
    assert_eq!(file.records[0].date.day, 29);
}
