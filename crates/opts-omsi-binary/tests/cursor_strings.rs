//! Tests of the cursor's string readers (length-prefixed UTF-8 and UTF-16LE) and of
//! truncated input across all primitives.

use opts_omsi_binary::cursor::{Cursor, CursorError, LenWidth};

fn eof(offset: usize, needed: usize, remaining: usize) -> CursorError {
    CursorError::Eof {
        offset,
        needed,
        remaining,
    }
}

#[test]
fn len_prefixed_str_u8_u16_u32() {
    let mut c = Cursor::new(b"\x03abc");
    assert_eq!(c.read_len_prefixed_str(LenWidth::U8), Ok("abc"));

    let mut c = Cursor::new(b"\x02\x00hi");
    assert_eq!(c.read_len_prefixed_str(LenWidth::U16), Ok("hi"));

    let mut c = Cursor::new(b"\x01\x00\x00\x00z");
    assert_eq!(c.read_len_prefixed_str(LenWidth::U32), Ok("z"));
    assert_eq!(c.remaining(), 0);
}

#[test]
fn len_prefixed_str_zero_length_is_empty() {
    let mut c = Cursor::new(&[0u8]);
    assert_eq!(c.read_len_prefixed_str(LenWidth::U8), Ok(""));
}

#[test]
fn len_prefixed_str_invalid_utf8_is_an_error() {
    let mut c = Cursor::new(&[0x02, 0xFF, 0xFE]);
    assert_eq!(
        c.read_len_prefixed_str(LenWidth::U8),
        Err(CursorError::Utf8 { offset: 1 })
    );
}

#[test]
fn utf16_str_decodes_code_units() {
    // "aé" then a surrogate pair for U+1F600.
    let bytes = [0x61, 0x00, 0xE9, 0x00, 0x3D, 0xD8, 0x00, 0xDE];
    let mut c = Cursor::new(&bytes);
    assert_eq!(
        c.read_utf16_str(bytes.len()),
        Ok("a\u{e9}\u{1F600}".to_owned())
    );
    assert_eq!(c.remaining(), 0);
}

#[test]
fn utf16_str_odd_byte_count_is_an_error() {
    let mut c = Cursor::new(&[0x61, 0x00, 0x62]);
    assert_eq!(
        c.read_utf16_str(3),
        Err(CursorError::Utf16 {
            offset: 0,
            reason: "odd byte count"
        })
    );
    assert_eq!(c.position(), 0, "a failed read must not advance");
}

#[test]
fn utf16_str_unpaired_surrogate_is_an_error() {
    let mut c = Cursor::new(&[0x3D, 0xD8]);
    assert_eq!(
        c.read_utf16_str(2),
        Err(CursorError::Utf16 {
            offset: 0,
            reason: "unpaired surrogate"
        })
    );
}

#[test]
fn length_prefix_past_end_is_an_error() {
    // Prefix claims 9 bytes, only 2 follow.
    let mut c = Cursor::new(&[0x09, b'a', b'b']);
    assert_eq!(c.read_len_prefixed_str(LenWidth::U8), Err(eof(1, 9, 2)));
}

#[test]
fn huge_u32_length_prefix_is_an_error_not_an_allocation() {
    let mut c = Cursor::new(&[0xFF, 0xFF, 0xFF, 0xFF, b'x']);
    assert!(c.read_len_prefixed_str(LenWidth::U32).is_err());
}

#[test]
fn utf16_past_end_is_an_error() {
    let mut c = Cursor::new(&[0x61, 0x00]);
    assert_eq!(c.read_utf16_str(4), Err(eof(0, 4, 2)));
}

#[test]
fn every_truncation_of_a_mixed_record_fails_without_panic() {
    // u8, u16, u32, f32, f64, len-prefixed str (u16), utf16 (4 bytes).
    let mut rec = vec![7u8];
    rec.extend(0x1122u16.to_le_bytes());
    rec.extend(0x3344_5566u32.to_le_bytes());
    rec.extend(2.5f32.to_le_bytes());
    rec.extend(8.0f64.to_le_bytes());
    rec.extend(2u16.to_le_bytes());
    rec.extend(b"ok");
    rec.extend([0x61, 0x00, 0x62, 0x00]);

    let read_all = |bytes: &[u8]| -> Result<(), CursorError> {
        let mut c = Cursor::new(bytes);
        c.read_u8()?;
        c.read_u16()?;
        c.read_u32()?;
        c.read_f32()?;
        c.read_f64()?;
        c.read_len_prefixed_str(LenWidth::U16)?;
        c.read_utf16_str(4)?;
        Ok(())
    };
    assert_eq!(read_all(&rec), Ok(()));
    for cut in 0..rec.len() {
        assert!(read_all(&rec[..cut]).is_err(), "cut at {cut} must fail");
    }
}
