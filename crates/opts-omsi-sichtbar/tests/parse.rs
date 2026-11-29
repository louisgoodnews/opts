//! Tests of the `.sichtbar` / `.unsichtbar` reader on synthetic fixtures built in code
//! (ADR-0002: no install content).

use opts_omsi_sichtbar::{
    parse, SichtbarError, SichtbarValue, Visibility, EXTENSION, EXTENSION_INVISIBLE,
};

/// A synthetic spline file: a credit line, CRLF ends, a texture, a material with the alpha mode,
/// a path, a profile with two profile points. No final line break.
fn fixture(alpha: &str) -> Vec<u8> {
    format!(
        "\u{b0}\u{b0}Creator: synthetic \u{b0}\u{b0}\r\n\r\n[texture]\r\nDemo_Alpha.dds\r\n[matl]\r\nDemo_Alpha.dds\r\n0\r\n[matl_alpha]\r\n{alpha}\r\n[path]\r\n1.5\r\n[profile]\r\n-2\r\n[profilepnt]\r\n0.25 1\r\n[profilepnt]\r\n-1 2"
    )
    .into_bytes()
}

#[test]
fn extensions_are_the_two_variants() {
    assert_eq!(EXTENSION, "sichtbar");
    assert_eq!(EXTENSION_INVISIBLE, "unsichtbar");
    assert_eq!(
        Visibility::from_extension("sichtbar"),
        Some(Visibility::Visible)
    );
    assert_eq!(
        Visibility::from_extension("UNSICHTBAR"),
        Some(Visibility::Invisible)
    );
    assert_eq!(Visibility::from_extension("sli"), None);
    assert_eq!(Visibility::Invisible.extension(), "unsichtbar");
}

#[test]
fn valid_minimal_file_parses_to_typed_blocks_in_order() {
    let file = parse(&fixture("0"), Visibility::Visible).expect("synthetic fixture is valid");
    assert_eq!(file.visibility, Visibility::Visible);
    let keys: Vec<&str> = file.blocks.iter().map(|b| b.keyword.as_str()).collect();
    assert_eq!(
        keys,
        [
            "texture",
            "matl",
            "matl_alpha",
            "path",
            "profile",
            "profilepnt",
            "profilepnt"
        ]
    );
    let alpha = file.get("MATL_ALPHA").expect("lookup ignores case");
    assert_eq!(alpha.line, 8);
    assert_eq!(alpha.values, [SichtbarValue::Integer(0)]);
    let path = file.get("path").expect("path block");
    assert_eq!(path.values, [SichtbarValue::Decimal(1.5)]);
    let matl = file.get("matl").expect("matl block");
    assert_eq!(
        matl.values,
        [
            SichtbarValue::Text("Demo_Alpha.dds".into()),
            SichtbarValue::Integer(0)
        ]
    );
    let points: Vec<_> = file
        .blocks
        .iter()
        .filter(|b| b.keyword == "profilepnt")
        .map(|b| b.values.clone())
        .collect();
    assert_eq!(
        points,
        [
            vec![SichtbarValue::Text("0.25 1".into())],
            vec![SichtbarValue::Text("-1 2".into())]
        ],
        "a value line with two numbers is one text value"
    );
}

#[test]
fn the_invisible_variant_is_the_same_reader_with_its_flag() {
    let file = parse(&fixture("1"), Visibility::Invisible).expect("synthetic fixture is valid");
    assert_eq!(file.visibility, Visibility::Invisible);
    assert_eq!(
        file.get("matl_alpha").expect("block").values,
        [SichtbarValue::Integer(1)]
    );
}

#[test]
fn a_file_cut_off_at_a_line_boundary_still_parses() {
    let bytes = fixture("0");
    let cut = &bytes[..bytes.len() - "\r\n-1 2".len()];
    let file = parse(cut, Visibility::Visible).expect("no end marker in the format");
    assert_eq!(file.blocks.last().expect("blocks").keyword, "profilepnt");
}

#[test]
fn a_truncated_keyword_line_returns_an_error_and_does_not_panic() {
    let bytes = fixture("0");
    let start = bytes
        .windows(b"[profile]".len())
        .position(|w| w == b"[profile]")
        .expect("fixture has a profile line");
    let cut = &bytes[..start + "[prof".len()];
    let result = parse(cut, Visibility::Visible);
    assert!(
        matches!(result, Err(SichtbarError::UnterminatedKeyword { .. })),
        "got {result:?}"
    );
}

#[test]
fn every_truncation_point_returns_a_result_without_panicking() {
    let bytes = fixture("0");
    for end in 0..=bytes.len() {
        let _ = parse(&bytes[..end], Visibility::Visible);
    }
}

#[test]
fn utf16_byte_order_mark_is_an_encoding_error() {
    let mut bytes = vec![0xFF, 0xFE];
    for unit in "[matl]\r\n0".encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    assert!(matches!(
        parse(&bytes, Visibility::Visible),
        Err(SichtbarError::Encoding {
            reason: "UTF-16 byte order mark"
        })
    ));
}

#[test]
fn nul_bytes_are_an_encoding_error() {
    let mut bytes = fixture("0");
    bytes.insert(20, 0);
    assert!(matches!(
        parse(&bytes, Visibility::Visible),
        Err(SichtbarError::Encoding { reason: "NUL byte" })
    ));
}

#[test]
fn empty_and_keywordless_inputs_are_errors() {
    assert_eq!(
        parse(b" \r\n", Visibility::Visible),
        Err(SichtbarError::Empty)
    );
    assert_eq!(
        parse(
            "\u{b0}\u{b0}credit only\u{b0}\u{b0}\r\n".as_bytes(),
            Visibility::Visible
        ),
        Err(SichtbarError::NoKeyword)
    );
}

#[test]
fn a_bracketed_name_that_is_not_a_keyword_is_an_error() {
    assert_eq!(
        parse(b"[matl alpha]\r\n0\r\n", Visibility::Visible),
        Err(SichtbarError::BadKeyword { line: 1 })
    );
}
