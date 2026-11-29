//! Structure facts of valid documents: kind, doctype, title, body children, encodings that parse.

mod common;

use common::fixture;
use opts_omsi_html::{parse, DocumentKind, EXTENSION};

fn with_bom(bytes: &[u8]) -> Vec<u8> {
    let mut out = vec![0xEF, 0xBB, 0xBF];
    out.extend_from_slice(bytes);
    out
}

fn utf16le_with_bom(text: &str) -> Vec<u8> {
    let mut out = vec![0xFF, 0xFE];
    for unit in text.encode_utf16() {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out
}

#[test]
fn extension_constant_is_html() {
    assert_eq!(EXTENSION, "html");
}

#[test]
fn valid_minimal_page_reports_kind_doctype_title_and_body_children() {
    let doc = parse(&fixture()).expect("synthetic fixture is valid");
    assert_eq!(doc.kind, DocumentKind::Html);
    assert!(doc.doctype);
    assert_eq!(doc.title.as_deref(), Some("Synthetic Title"));
    // The script, the `<p>` and the `<div>` are direct children of `<body>`; the comment's
    // content, the `<b>` and the `<br>` (inside the paragraph) are not counted.
    assert_eq!(doc.body_children, 3);
}

#[test]
fn utf8_bom_is_stripped_and_the_page_parses() {
    let doc = parse(&with_bom(&fixture())).expect("BOM is allowed");
    assert_eq!(doc.title.as_deref(), Some("Synthetic Title"));
}

#[test]
fn utf16_little_endian_with_mark_parses_to_the_same_structure() {
    let text = String::from_utf8(fixture()).unwrap();
    let from_utf8 = parse(text.as_bytes()).unwrap();
    let from_utf16 = parse(&utf16le_with_bom(&text)).expect("UTF-16 with a mark is allowed");
    assert_eq!(from_utf16, from_utf8);
}

#[test]
fn fragment_without_html_root_is_a_fragment() {
    let doc = parse(b"<div><span>x</span></div>").unwrap();
    assert_eq!(doc.kind, DocumentKind::Fragment);
    assert!(!doc.doctype);
    assert_eq!(doc.title, None);
    assert_eq!(doc.body_children, 0);
}

#[test]
fn only_the_first_title_is_reported_and_entities_are_kept_as_written() {
    let doc =
        parse(b"<html><title>A &amp; B</title><title>later</title><body></body></html>").unwrap();
    assert_eq!(doc.title.as_deref(), Some("A &amp; B"));
}

#[test]
fn script_and_style_content_is_not_parsed() {
    // The script text contains an unbalanced `</div>`; it must not be read as markup.
    let doc = parse(b"<html><body><script>document.write(\"</div>\")</script></body></html>")
        .expect("raw text is skipped");
    assert_eq!(doc.body_children, 1);
}

#[test]
fn comment_content_is_not_parsed() {
    let doc = parse(b"<html><body><!-- </p> --></body></html>").expect("comment is skipped");
    assert_eq!(doc.body_children, 0);
}

#[test]
fn void_elements_need_no_end_tag() {
    let doc = parse(b"<html><body><br><img src=\"a.png\"><hr/></body></html>").unwrap();
    assert_eq!(doc.body_children, 3);
}

#[test]
fn quoted_attribute_with_a_closing_bracket_does_not_end_the_tag() {
    let doc = parse(b"<html><body><a title=\"x > y\">link</a></body></html>").unwrap();
    assert_eq!(doc.body_children, 1);
}
