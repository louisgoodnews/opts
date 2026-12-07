//! Parity of the font records with the parser: each field of each record equals the parser's
//! value for the same bytes, and the bridge gives the parser's values back.

use opts_omsi::formats::oft as parser;

use super::*;

const SAMPLE: &str = "\tcomment\r\n[newfont]\r\nDemo\r\nd.bmp\r\nd_a.bmp\r\n16\r\n2\r\n[char]\r\nA\r\n0\r\n9\r\n0\r\n[char]\r\n \r\n9\r\n13\r\n0\r\n[char]\r\nB\r\nx\r\n1\r\n2\r\n[newfont]\r\nSecond\r\nb.bmp\r\nb_a.bmp\r\n8\r\n0\r\n[char]\r\nZ\r\n3\r\n7\r\n1\r\n";

#[test]
fn record_equals_parser_field_by_field() {
    let parsed = parser::OftFile::parse(SAMPLE.as_bytes()).expect("parse");
    let rec = oft_from_bytes(SAMPLE.as_bytes()).expect("record");
    assert_eq!(rec.fonts.len(), parsed.fonts.len());
    for (r, p) in rec.fonts.iter().zip(&parsed.fonts) {
        assert_eq!(r.name, p.name);
        assert_eq!(r.bitmap, p.bitmap);
        assert_eq!(r.alpha, p.alpha);
        assert_eq!(r.line_height, p.line_height);
        assert_eq!(r.gap, p.gap);
        assert_eq!(r.chars.len(), p.chars.len());
        for (c, g) in &p.chars {
            let rg = r.chars.get(c).expect("char copied");
            assert_eq!(
                (rg.x_start, rg.x_end, rg.y_top),
                (g.x_start, g.x_end, g.y_top)
            );
        }
    }
}

#[test]
fn bridge_gives_the_parser_values_back() {
    let parsed = parser::OftFile::parse(SAMPLE.as_bytes()).expect("parse");
    let back = oft_file_to_parsed(&oft_from_parsed(&parsed));
    assert_eq!(back, parsed);
}

#[test]
fn malformed_bytes_are_an_error() {
    assert!(oft_from_bytes(b"[newfont]\nDemo\n").is_err());
}
