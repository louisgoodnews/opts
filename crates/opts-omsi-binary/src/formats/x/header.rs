//! 16-byte header validator for Microsoft DirectX `.x` files.
//!
//! Format specification per `docs/src/formats/binary/x.md`:
//! - Bytes 0..4: Magic `xof ` (ASCII)
//! - Bytes 4..8: Version `0303` or `0302` (ASCII)
//! - Bytes 8..12: Format `txt ` or `bin ` (ASCII)
//! - Bytes 12..16: Float size `0032` or `0064` (ASCII)

use crate::formats::x::error::XParseError;

/// Mandatory magic prefix for DirectX `.x` files.
pub const XOF_MAGIC: &[u8; 4] = b"xof ";

/// Length of the standard DirectX `.x` header in bytes.
pub const HEADER_LEN: usize = 16;

/// Parsed metadata from the 16-byte DirectX `.x` header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XHeader {
    /// Major and minor version numbers (e.g. `(3, 3)` for `0303`).
    pub version: (u8, u8),
    /// Bit width of floating-point values (32 or 64).
    pub float_bits: u8,
    /// `true` for the binary (`bin `) encoding, `false` for text (`txt `).
    pub binary: bool,
}

/// Parses and validates the 16-byte DirectX `.x` header.
///
/// # Arguments
/// * `bytes` - Raw byte slice of the file.
///
/// # Returns
/// * `Ok((XHeader, &[u8]))` - Header metadata and the remaining byte slice.
/// * `Err(XParseError)` - If the buffer is truncated, has invalid magic, or is an unsupported variant.
pub fn parse_header(bytes: &[u8]) -> Result<(XHeader, &[u8]), XParseError> {
    if bytes.len() < HEADER_LEN {
        return Err(XParseError::TruncatedHeader(bytes.len()));
    }

    let magic: [u8; 4] = [bytes[0], bytes[1], bytes[2], bytes[3]];
    if &magic != XOF_MAGIC {
        return Err(XParseError::InvalidMagic(magic));
    }

    let version_str = match std::str::from_utf8(&bytes[4..8]) {
        Ok(s) => s,
        Err(_) => {
            return Err(XParseError::UnsupportedVersion(
                String::from_utf8_lossy(&bytes[4..8]).to_string(),
            ))
        }
    };

    let version = match version_str {
        "0303" => (3, 3),
        "0302" => (3, 2),
        other => return Err(XParseError::UnsupportedVersion(other.to_string())),
    };

    let format_str = match std::str::from_utf8(&bytes[8..12]) {
        Ok(s) => s,
        Err(_) => {
            return Err(XParseError::UnsupportedFormat(
                String::from_utf8_lossy(&bytes[8..12]).to_string(),
            ))
        }
    };

    let binary = match format_str {
        "txt " => false,
        "bin " => true,
        other => return Err(XParseError::UnsupportedFormat(other.to_string())),
    };

    let float_str = match std::str::from_utf8(&bytes[12..16]) {
        Ok(s) => s,
        Err(_) => {
            return Err(XParseError::UnsupportedFloatSize(
                String::from_utf8_lossy(&bytes[12..16]).to_string(),
            ))
        }
    };

    let float_bits = match float_str {
        "0032" => 32,
        "0064" => 64,
        other => return Err(XParseError::UnsupportedFloatSize(other.to_string())),
    };

    let header = XHeader {
        version,
        float_bits,
        binary,
    };

    Ok((header, &bytes[HEADER_LEN..]))
}

#[cfg(test)]
#[path = "header/tests/unit.rs"]
mod tests;
