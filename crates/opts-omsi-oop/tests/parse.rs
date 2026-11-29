//! Tests of the `.oop` reader on synthetic fixtures built in code (ADR-0002: no install content).

use opts_omsi_oop::{parse, OopError, OopValue, EXTENSION};

/// A synthetic preset: a banner comment, CRLF ends, a path, integers, a decimal, bare flags, a
/// multi-value block. No final line break, as 6 of the 75 installed files have.
fn fixture() -> Vec<u8> {
    " SYNTHETIC ------\r\n\r\n[last_map]\r\nmaps\\Demo\r\n\r\n[last_driver]\r\n\r\n[maxFPS]\r\n60\r\n[sound_vol_master]\r\n0.75\r\n[ticketselling]\r\n[texfilter]\r\n2\r\n1\r\n0\r\n-1\r\n\r\n[ticketselling_end]\r\n\r\n[aimaxcountrandom]\r\n1\r\n2\r\n3\r\n4\r\n5\r\n6\r\n7\r\n8\r\n9"
        .as_bytes()
        .to_vec()
}

#[test]
fn extension_constant_is_oop() {
    assert_eq!(EXTENSION, "oop");
}

#[test]
fn valid_minimal_file_parses_to_typed_blocks_in_order() {
    let file = parse(&fixture()).expect("synthetic fixture is valid");
    let keys: Vec<&str> = file.settings.iter().map(|s| s.keyword.as_str()).collect();
    assert_eq!(
        keys,
        [
            "last_map",
            "last_driver",
            "maxfps",
            "sound_vol_master",
            "ticketselling",
            "texfilter",
            "ticketselling_end",
            "aimaxcountrandom"
        ]
    );
    let map = file.get("LAST_MAP").expect("lookup ignores case");
    assert_eq!(map.line, 3);
    assert_eq!(map.values, [OopValue::Text("maps\\Demo".into())]);
    assert!(
        file.get("last_driver").unwrap().values.is_empty(),
        "bare block"
    );
    assert_eq!(file.get("maxfps").unwrap().values, [OopValue::Integer(60)]);
    assert_eq!(
        file.get("sound_vol_master").unwrap().values,
        [OopValue::Decimal(0.75)]
    );
    assert_eq!(
        file.get("texfilter").unwrap().values,
        [
            OopValue::Integer(2),
            OopValue::Integer(1),
            OopValue::Integer(0),
            OopValue::Integer(-1)
        ]
    );
    assert!(file.get("missing").is_none());
}

#[test]
fn banner_comment_is_not_a_value() {
    let file = parse(&fixture()).unwrap();
    // The indented banner line sits before the first keyword and is also never a value.
    assert_eq!(file.settings[0].values.len(), 1);
}

#[test]
fn nine_values_are_kept_in_file_order() {
    let file = parse(&fixture()).unwrap();
    let block = file.get("aimaxcountrandom").unwrap();
    assert_eq!(block.values.len(), 9);
    assert_eq!(block.values[8], OopValue::Integer(9));
}

#[test]
fn file_without_final_line_break_parses() {
    assert!(parse(&fixture()).is_ok());
}

#[test]
fn truncated_inside_a_keyword_line_is_an_error_and_does_not_panic() {
    let bytes = fixture();
    let cut = bytes
        .windows(8)
        .position(|w| w == b"[maxFPS]")
        .expect("fixture has the keyword")
        + 4; // "[maxF" with no closing bracket
    match parse(&bytes[..cut]) {
        Err(OopError::UnterminatedKeyword { line }) => assert_eq!(line, 8),
        other => panic!("expected UnterminatedKeyword, got {other:?}"),
    }
}

#[test]
fn every_prefix_of_the_fixture_is_handled_without_panic() {
    let bytes = fixture();
    for n in 0..=bytes.len() {
        let _ = parse(&bytes[..n]);
    }
}

#[test]
fn cut_at_a_line_boundary_parses_because_the_format_has_no_end_marker() {
    let bytes = fixture();
    let cut = bytes.windows(8).position(|w| w == b"[maxFPS]").unwrap();
    let file = parse(&bytes[..cut]).expect("cut between blocks is not detectable");
    assert_eq!(file.settings.last().unwrap().keyword, "last_driver");
}

#[test]
fn utf16_byte_order_mark_is_an_encoding_error() {
    let mut bytes = vec![0xFF, 0xFE];
    for u in "[last_map]\r\n".encode_utf16() {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    assert_eq!(
        parse(&bytes),
        Err(OopError::Encoding {
            reason: "UTF-16 byte order mark"
        })
    );
}

#[test]
fn nul_bytes_without_a_mark_are_an_encoding_error() {
    let bytes = b"[last_map]\r\n\0m\0a\0p\0s\0";
    assert_eq!(parse(bytes), Err(OopError::Encoding { reason: "NUL byte" }));
}

#[test]
fn cp1252_value_decodes_to_text() {
    // "Gr\xF6\xDFe" is invalid UTF-8; the CP1252 fallback gives "Größe".
    let file = parse(b"[last_map]\r\nGr\xF6\xDFe\r\n").unwrap();
    assert_eq!(
        file.get("last_map").unwrap().values,
        [OopValue::Text("Größe".into())]
    );
}

#[test]
fn empty_and_keywordless_input_are_errors() {
    assert_eq!(parse(b""), Err(OopError::Empty));
    assert_eq!(parse(b" \r\n\t\r\n"), Err(OopError::Empty));
    assert_eq!(parse(b" only a comment\r\n"), Err(OopError::NoKeyword));
}

#[test]
fn bracketed_name_that_is_not_a_keyword_is_an_error() {
    assert_eq!(parse(b"[]\r\n"), Err(OopError::BadKeyword { line: 1 }));
    assert_eq!(
        parse(b"[last map]\r\n"),
        Err(OopError::BadKeyword { line: 1 })
    );
}
