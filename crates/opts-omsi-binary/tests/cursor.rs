//! Tests of the bounds-checked byte cursor: integers, floats, raw bytes and bounds errors.
//! String and truncation tests are in `cursor_strings.rs`.

use opts_omsi_binary::cursor::{Cursor, CursorError, LenWidth};

fn eof(offset: usize, needed: usize, remaining: usize) -> CursorError {
    CursorError::Eof {
        offset,
        needed,
        remaining,
    }
}

#[test]
fn u8_reads_and_advances() {
    let mut c = Cursor::new(&[0xAB, 0xCD]);
    assert_eq!(c.read_u8(), Ok(0xAB));
    assert_eq!(c.position(), 1);
    assert_eq!(c.remaining(), 1);
    assert_eq!(c.read_u8(), Ok(0xCD));
    assert_eq!(c.remaining(), 0);
}

#[test]
fn u16_is_little_endian() {
    let mut c = Cursor::new(&[0x34, 0x12]);
    assert_eq!(c.read_u16(), Ok(0x1234));
    assert_eq!(c.position(), 2);
}

#[test]
fn u32_is_little_endian() {
    let mut c = Cursor::new(&[0x78, 0x56, 0x34, 0x12]);
    assert_eq!(c.read_u32(), Ok(0x1234_5678));
}

#[test]
fn i32_is_little_endian_and_signed() {
    let bytes = (-2i32).to_le_bytes();
    let mut c = Cursor::new(&bytes);
    assert_eq!(c.read_i32(), Ok(-2));
}

#[test]
fn f32_and_f64_round_trip_known_bits() {
    let f32_bytes = 1.5f32.to_le_bytes();
    let mut c = Cursor::new(&f32_bytes);
    assert_eq!(c.read_f32(), Ok(1.5));
    let f64_bytes = (-0.25f64).to_le_bytes();
    let mut c = Cursor::new(&f64_bytes);
    assert_eq!(c.read_f64(), Ok(-0.25));
    // Known bit pattern of 1.0f32 (0x3F80_0000), stored little-endian.
    let mut c = Cursor::new(&[0x00, 0x00, 0x80, 0x3F]);
    assert_eq!(c.read_f32(), Ok(1.0));
}

#[test]
fn read_bytes_borrows_exact_slice() {
    let data = [1u8, 2, 3, 4];
    let mut c = Cursor::new(&data);
    assert_eq!(c.read_bytes(3), Ok(&data[..3]));
    assert_eq!(c.read_bytes(1), Ok(&data[3..]));
    assert_eq!(c.read_bytes(0), Ok(&data[4..]));
}

#[test]
fn out_of_bounds_u8_reports_offset_and_remaining() {
    let mut c = Cursor::new(&[]);
    assert_eq!(c.read_u8(), Err(eof(0, 1, 0)));
}

#[test]
fn out_of_bounds_u16_is_an_error() {
    let mut c = Cursor::new(&[0x01]);
    assert_eq!(c.read_u16(), Err(eof(0, 2, 1)));
    assert_eq!(c.position(), 0, "a failed read must not advance");
}

#[test]
fn out_of_bounds_u32_after_partial_read_reports_position() {
    let mut c = Cursor::new(&[0, 0, 0, 0, 1, 2]);
    assert_eq!(c.read_u32(), Ok(0));
    assert_eq!(c.read_u32(), Err(eof(4, 4, 2)));
}

#[test]
fn out_of_bounds_i32_f32_f64_are_errors() {
    let mut c = Cursor::new(&[0, 0, 0]);
    assert_eq!(c.read_i32(), Err(eof(0, 4, 3)));
    assert_eq!(c.read_f32(), Err(eof(0, 4, 3)));
    let mut c = Cursor::new(&[0; 7]);
    assert_eq!(c.read_f64(), Err(eof(0, 8, 7)));
}

#[test]
fn out_of_bounds_read_bytes_is_an_error() {
    let mut c = Cursor::new(&[1, 2]);
    assert_eq!(c.read_bytes(3), Err(eof(0, 3, 2)));
}

#[test]
fn empty_input_is_end_of_input_for_every_primitive() {
    let mut c = Cursor::new(&[]);
    assert!(c.read_u8().is_err());
    assert!(c.read_u16().is_err());
    assert!(c.read_u32().is_err());
    assert!(c.read_i32().is_err());
    assert!(c.read_f32().is_err());
    assert!(c.read_f64().is_err());
    assert!(c.read_len_prefixed_str(LenWidth::U8).is_err());
    assert!(c.read_utf16_str(2).is_err());
    assert_eq!(c.position(), 0);
}
