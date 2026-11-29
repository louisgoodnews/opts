//! The bitmap family: the `BITMAPFILEHEADER` and the `BITMAPINFOHEADER` that follows it.
//!
//! All 37 installed bitmaps have a 40-byte info header, 24 bits per pixel, pixel data at byte 54,
//! and a file-size field equal to their length. The reader checks those and reads the size and
//! the dimensions; the pixel data is not decoded.

use opts_omsi_binary::cursor::Cursor;

use crate::RraError;

/// The fields of a bitmap header that the reader reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BitmapHeader {
    /// The file-size field of the file header, in bytes.
    pub file_size: u32,
    /// Byte offset of the pixel data, from the file header.
    pub pixel_offset: u32,
    /// Width in pixels, from the info header.
    pub width: i32,
    /// Height in pixels; positive for bottom-up rows.
    pub height: i32,
    /// Bits per pixel (24 in every installed file).
    pub bits_per_pixel: u16,
}

/// Size of the info header this reader accepts (`BITMAPINFOHEADER`).
const INFO_HEADER_SIZE: u32 = 40;

/// Parses a bitmap whose first two bytes are `BM`.
///
/// # Errors
/// [`RraError::Truncated`] if the input ends inside the headers, [`RraError::SizeMismatch`] if the
/// file-size field differs from the input length, [`RraError::Bitmap`] for an info header other
/// than 40 bytes or a plane count other than 1.
pub fn parse_bitmap(bytes: &[u8]) -> Result<BitmapHeader, RraError> {
    let mut cursor = Cursor::new(bytes);
    let _magic = cursor.read_bytes(2)?;
    let file_size = cursor.read_u32()?;
    let _reserved = cursor.read_u32()?;
    let pixel_offset = cursor.read_u32()?;
    let info_size = cursor.read_u32()?;
    let width = cursor.read_i32()?;
    let height = cursor.read_i32()?;
    let planes = cursor.read_u16()?;
    let bits_per_pixel = cursor.read_u16()?;

    if info_size != INFO_HEADER_SIZE {
        return Err(RraError::Bitmap {
            reason: "info header is not 40 bytes",
        });
    }
    if planes != 1 {
        return Err(RraError::Bitmap {
            reason: "plane count is not 1",
        });
    }
    if usize::try_from(file_size).ok() != Some(bytes.len()) {
        return Err(RraError::SizeMismatch {
            declared: file_size,
            actual: bytes.len(),
        });
    }
    Ok(BitmapHeader {
        file_size,
        pixel_offset,
        width,
        height,
        bits_per_pixel,
    })
}
