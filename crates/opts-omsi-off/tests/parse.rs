//! Tests of the `.off` reader on synthetic fixtures built in code (ADR-0002: no install content).

use opts_omsi_off::{parse, OffError, EXTENSION};

/// A synthetic list: a banner and a note before the first item, CRLF ends, two items with a blank
/// line between them, no final line break.
fn fixture() -> Vec<u8> {
    "*****\r\nSYNTHETIC NOTE\r\n*****\r\n\r\n[item]\r\nAlpha Sign\r\nclass_one\r\nalpha.dds\r\n\r\n[item]\r\nBeta Sign\r\nclass_two\r\nbeta.tga"
        .as_bytes()
        .to_vec()
}

#[test]
fn extension_constant_is_off() {
    assert_eq!(EXTENSION, "off");
}

#[test]
fn valid_minimal_file_parses_to_typed_items_in_order() {
    let file = parse(&fixture()).expect("synthetic fixture is valid");
    assert_eq!(file.items.len(), 2);
    let first = &file.items[0];
    assert_eq!(first.line, 5);
    assert_eq!(first.name, "Alpha Sign");
    assert_eq!(first.texture_class, "class_one");
    assert_eq!(first.texture_file, "alpha.dds");
    let second = &file.items[1];
    assert_eq!(second.line, 10);
    assert_eq!(second.name, "Beta Sign");
    assert_eq!(second.texture_file, "beta.tga");
}

#[test]
fn free_text_before_the_first_item_is_not_kept() {
    let file = parse(&fixture()).unwrap();
    assert!(file.items.iter().all(|i| !i.name.contains("NOTE")));
}

#[test]
fn file_without_final_line_break_parses() {
    assert!(parse(&fixture()).is_ok());
}

#[test]
fn lf_line_ends_parse_the_same_as_crlf() {
    let lf: Vec<u8> = fixture().into_iter().filter(|&b| b != b'\r').collect();
    assert_eq!(parse(&lf), parse(&fixture()));
}

#[test]
fn block_with_two_field_lines_is_truncated_and_reported() {
    let bytes = b"[item]\r\nOnly Name\r\nonly_class\r\n";
    assert_eq!(
        parse(bytes),
        Err(OffError::TruncatedItem { line: 1, found: 2 })
    );
}

#[test]
fn every_prefix_of_the_fixture_is_handled_without_panic() {
    let bytes = fixture();
    for n in 0..=bytes.len() {
        let _ = parse(&bytes[..n]);
    }
}

#[test]
fn cut_inside_the_last_block_is_an_error() {
    let bytes = fixture();
    // Drop the last field line ("beta.tga") and its line break: the second block is short.
    let cut = bytes.windows(8).position(|w| w == b"beta.tga").unwrap();
    assert_eq!(
        parse(&bytes[..cut]),
        Err(OffError::TruncatedItem { line: 10, found: 2 })
    );
}

#[test]
fn utf16_byte_order_mark_is_an_encoding_error() {
    let mut bytes = vec![0xFF, 0xFE];
    for u in "[item]\r\n".encode_utf16() {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    assert_eq!(
        parse(&bytes),
        Err(OffError::Encoding {
            reason: "UTF-16 byte order mark"
        })
    );
}

#[test]
fn nul_bytes_without_a_mark_are_an_encoding_error() {
    let bytes = b"[item]\r\n\0A\0\r\n";
    assert_eq!(parse(bytes), Err(OffError::Encoding { reason: "NUL byte" }));
}

#[test]
fn cp1252_field_decodes_to_text() {
    // "Gr\xF6\xDFe" is invalid UTF-8; the CP1252 fallback gives "Größe".
    let file = parse(b"[item]\r\nGr\xF6\xDFe\r\nclass\r\ntex.dds\r\n").unwrap();
    assert_eq!(file.items[0].name, "Größe");
}

#[test]
fn empty_and_itemless_input_are_errors() {
    assert_eq!(parse(b""), Err(OffError::Empty));
    assert_eq!(parse(b" \r\n\t\r\n"), Err(OffError::Empty));
    assert_eq!(parse(b"just a note\r\n"), Err(OffError::NoItem));
}

#[test]
fn blank_field_line_is_an_error() {
    assert_eq!(
        parse(b"[item]\r\n\r\nclass\r\ntex.dds\r\n"),
        Err(OffError::EmptyField { line: 1 })
    );
}

#[test]
fn indented_item_block_is_an_example_not_an_item() {
    // The installed werbungen files open with one indented [item] block before the real items.
    let file = parse(b" [item]\r\n Example\r\n example_class\r\n example.tga\r\n\r\n[item]\r\nReal\r\nclass\r\nreal.dds\r\n").unwrap();
    assert_eq!(file.items.len(), 1);
    assert_eq!(file.items[0].name, "Real");
}
