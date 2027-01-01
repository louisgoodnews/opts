//! Unit tests of `opts-omsi-map/src/formats/map/osn.rs`.

use super::*;

fn utf16(text: &str) -> Vec<u8> {
    let mut out = vec![0xFF, 0xFE];
    out.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
    out
}

const BLOCK: &str = "[egopos]\r\n0\r\n\r\n[time]\r\n1988\r\n126\r\n8\r\n45\r\n29.7685798193463\r\n\r\n[vehicles]\r\n";

#[test]
fn the_time_block_of_berlin_spandau_is_read() {
    let t = OsnTime::parse(&utf16(BLOCK)).expect("block");
    assert_eq!(
        (t.year, t.day_of_year, t.hour, t.minute),
        (1988, 126, 8, 45)
    );
    assert!((t.second - 29.768).abs() < 1e-3);
    assert_eq!(t.clock(), (8, 45));
}

#[test]
fn utf8_and_a_decimal_comma_work_too() {
    let t = OsnTime::parse("[time]\n2020\n130\n9\n37\n10,5\n".as_bytes()).expect("block");
    assert_eq!(t.clock(), (9, 37));
    assert!((t.second - 10.5).abs() < 1e-9);
}

#[test]
fn a_missing_seconds_line_is_zero() {
    let t = OsnTime::parse("[time]\n2020\n130\n9\n37\n".as_bytes()).expect("block");
    assert_eq!(t.second, 0.0);
}

#[test]
fn a_truncated_file_still_gives_the_block() {
    let full = utf16(&format!("{BLOCK}{}", "x".repeat(10_000)));
    let cut = &full[..OSN_TIME_PREFIX_BYTES];
    assert_eq!(OsnTime::parse(cut).map(|t| t.clock()), Some((8, 45)));
    // A cut inside the block leaves no usable time.
    let early = &utf16(BLOCK)[..2 + 2 * "[egopos]\r\n0\r\n\r\n[time]\r\n19".len()];
    assert_eq!(OsnTime::parse(early), None);
}

#[test]
fn no_block_or_a_value_out_of_range_is_none() {
    assert_eq!(OsnTime::parse(&utf16("[egopos]\r\n0\r\n")), None);
    assert_eq!(OsnTime::parse(&[]), None);
    for bad in [
        "[time]\n2020\n130\n24\n10\n0\n",
        "[time]\n2020\n130\n9\n60\n0\n",
        "[time]\n2020\n0\n9\n10\n0\n",
        "[time]\n2020\n367\n9\n10\n0\n",
        "[time]\n2020\nx\n9\n10\n0\n",
    ] {
        assert_eq!(OsnTime::parse(bad.as_bytes()), None, "{bad:?}");
    }
}
