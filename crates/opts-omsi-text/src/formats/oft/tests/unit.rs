//! Unit tests of `opts-omsi-text/src/formats/oft.rs`.

use super::*;

#[test]
fn parses_fonts_and_chars() {
    let src = "\tcomment\r\n[newfont]\r\nDemo\r\nd.bmp\r\nd_a.bmp\r\n16\r\n2\r\n[char]\r\nA\r\n0\r\n9\r\n0\r\n[char]\r\n \r\n9\r\n13\r\n0\r\n[char]\r\nB\r\nx\r\n1\r\n2\r\n";
    let f = OftFile::parse(src.as_bytes()).expect("parse");
    assert_eq!(f.fonts.len(), 1);
    let font = &f.fonts[0];
    assert_eq!(
        (font.name.as_str(), font.line_height, font.gap),
        ("Demo", 16, 2)
    );
    assert_eq!(font.chars[&'A'].x_end, 9);
    assert_eq!(font.chars[&' '].x_start, 9);
    assert!(!font.chars.contains_key(&'B'));
}

#[test]
fn incomplete_font_block_is_an_error() {
    assert!(OftFile::parse(b"[newfont]\nDemo\n").is_err());
}
