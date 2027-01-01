//! Unit tests of `opts-bevy/src/texture/cfg_flags.rs`.

use super::*;

const WET: &str = "[moisture]\n[puddles]\n[surface]\n6\n";
const TUTORIAL: &str = "[surface]\n0\n\t[moisture] pasted tutorial\n\t[surface]\n\t15\n";

#[test]
fn keywords_and_surface_are_read() {
    let f = TextureFlags::parse(WET);
    assert!(f.moisture && f.puddles);
    assert_eq!(f.surface, Some(6));
}

#[test]
fn indented_tutorial_lines_are_ignored() {
    let f = TextureFlags::parse(TUTORIAL);
    assert!(!f.moisture && !f.puddles);
    assert_eq!(f.surface, Some(0));
}

#[test]
fn empty_and_crlf_files_parse() {
    assert_eq!(TextureFlags::parse(""), TextureFlags::default());
    let f = TextureFlags::parse("[MOISTURE]\r\n[surface]\r\n 8 \r\n");
    assert!(f.moisture);
    assert_eq!(f.surface, Some(8));
}

#[test]
fn corpus_style_counts_over_a_synthetic_fixture() {
    let fixture = [
        "[moisture]\n[puddles]\n[surface]\n6\n",
        "[moisture]\n",
        "[puddles]\n[surface]\n15\n",
        "[surface]\n1\n",
    ];
    let parsed: Vec<_> = fixture.iter().map(|t| TextureFlags::parse(t)).collect();
    assert_eq!(parsed.iter().filter(|f| f.moisture).count(), 2);
    assert_eq!(parsed.iter().filter(|f| f.puddles).count(), 2);
    assert_eq!(parsed.iter().filter(|f| f.surface.is_some()).count(), 3);
}

#[test]
fn wetness_applies_only_with_the_moisture_flag() {
    let wet = TextureFlags::parse(WET);
    let dry = TextureFlags::parse("[puddles]\n");
    assert_eq!(texture_wetness(wet, 1.0), 1.0);
    assert_eq!(texture_wetness(wet, 0.4), 0.4);
    assert_eq!(texture_wetness(wet, 3.0), 1.0);
    assert_eq!(texture_wetness(dry, 1.0), 0.0);
}
