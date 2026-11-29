//! Tests of the `.rra` reader, bitmap family: synthetic fixtures built in code (ADR-0002).

use opts_omsi_rra::{bitmap::BitmapHeader, parse, RraError, RraFile};

/// A synthetic 24-bit bitmap of `width` by `height` pixels with a 40-byte info header, pixel
/// data at byte 54 and a correct file-size field.
fn bitmap_fixture(width: i32, height: i32) -> Vec<u8> {
    let row = (width as usize * 3).div_ceil(4) * 4;
    let total = 54 + row * height as usize;
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&height.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&[0u8; 24]);
    out.resize(total, 0x7F);
    out
}

#[test]
fn valid_minimal_bitmap_parses_to_its_header() {
    let RraFile::Bitmap(header) = parse(&bitmap_fixture(2, 2)).expect("fixture is valid") else {
        panic!("BM must parse as the bitmap family");
    };
    assert_eq!(
        header,
        BitmapHeader {
            file_size: 70,
            pixel_offset: 54,
            width: 2,
            height: 2,
            bits_per_pixel: 24,
        }
    );
}

#[test]
fn every_truncation_of_the_bitmap_is_an_error_not_a_panic() {
    let bytes = bitmap_fixture(3, 2);
    for n in 0..bytes.len() {
        assert!(
            parse(&bytes[..n]).is_err(),
            "a prefix of {n} bytes must not parse"
        );
    }
    assert!(parse(&bytes).is_ok());
}

#[test]
fn bitmap_cut_inside_the_headers_is_truncated() {
    let err = parse(&bitmap_fixture(2, 2)[..20]).unwrap_err();
    assert!(matches!(err, RraError::Truncated(_)), "got {err:?}");
}

#[test]
fn bitmap_with_wrong_size_field_is_a_size_mismatch() {
    let mut bytes = bitmap_fixture(2, 2);
    bytes[2..6].copy_from_slice(&999u32.to_le_bytes());
    assert_eq!(
        parse(&bytes),
        Err(RraError::SizeMismatch {
            declared: 999,
            actual: 70,
        })
    );
}

#[test]
fn bitmap_with_other_info_header_size_is_rejected() {
    let mut bytes = bitmap_fixture(2, 2);
    bytes[14..18].copy_from_slice(&124u32.to_le_bytes());
    assert!(matches!(parse(&bytes), Err(RraError::Bitmap { .. })));
}
