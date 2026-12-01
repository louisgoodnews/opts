//! Strict decoding of `.olf` bytes: UTF-16LE with a BOM, UTF-8, or Windows-1252.

use crate::OlfError;

/// Windows-1252 code points for bytes `0x80..=0x9F`. `0` marks an undefined byte.
const CP1252_HIGH: [u16; 32] = [
    0x20AC, 0, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, //
    0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0, 0x017D, 0, //
    0, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, //
    0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0, 0x017E, 0x0178,
];

/// Decodes the bytes of an `.olf` file to text.
///
/// The encoding is chosen by the BOM and the content:
///
/// - `FF FE` prefix: UTF-16LE. An odd number of bytes after the BOM is
///   [`OlfError::Truncated`]; an unpaired surrogate is [`OlfError::Encoding`].
/// - `EF BB BF` prefix: the BOM is dropped and the rest is read as UTF-8.
/// - Otherwise: UTF-8 if the bytes are valid UTF-8, else Windows-1252. The five bytes that
///   Windows-1252 leaves undefined (`81 8D 8F 90 9D`) are an [`OlfError::Encoding`].
///
/// # Errors
///
/// Returns [`OlfError::Truncated`] or [`OlfError::Encoding`] as described above.
pub fn decode_text(bytes: &[u8]) -> Result<String, OlfError> {
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        return decode_utf16le(rest);
    }
    let body = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    match std::str::from_utf8(body) {
        Ok(text) => Ok(text.to_owned()),
        Err(_) => decode_cp1252(body),
    }
}

fn decode_utf16le(bytes: &[u8]) -> Result<String, OlfError> {
    if !bytes.len().is_multiple_of(2) {
        return Err(OlfError::Truncated {
            byte_len: bytes.len(),
        });
    }
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();

    let mut out = String::with_capacity(units.len());
    let mut i = 0;
    while let Some(&unit) = units.get(i) {
        let offset = 2 + 2 * i;
        let code_point = match unit {
            0xD800..=0xDBFF => match units.get(i + 1) {
                Some(&low) if (0xDC00..=0xDFFF).contains(&low) => {
                    i += 1;
                    0x10000 + ((u32::from(unit) - 0xD800) << 10) + (u32::from(low) - 0xDC00)
                }
                _ => {
                    return Err(OlfError::Encoding {
                        offset,
                        reason: "unpaired high surrogate",
                    })
                }
            },
            0xDC00..=0xDFFF => {
                return Err(OlfError::Encoding {
                    offset,
                    reason: "unpaired low surrogate",
                })
            }
            _ => u32::from(unit),
        };
        let c = char::from_u32(code_point).ok_or(OlfError::Encoding {
            offset,
            reason: "invalid code point",
        })?;
        out.push(c);
        i += 1;
    }
    Ok(out)
}

fn decode_cp1252(bytes: &[u8]) -> Result<String, OlfError> {
    let mut out = String::with_capacity(bytes.len());
    for (offset, &byte) in bytes.iter().enumerate() {
        let code_point = match byte {
            0x80..=0x9F => match CP1252_HIGH[usize::from(byte - 0x80)] {
                0 => {
                    return Err(OlfError::Encoding {
                        offset,
                        reason: "byte undefined in Windows-1252",
                    })
                }
                cp => u32::from(cp),
            },
            _ => u32::from(byte),
        };
        let c = char::from_u32(code_point).ok_or(OlfError::Encoding {
            offset,
            reason: "invalid code point",
        })?;
        out.push(c);
    }
    Ok(out)
}
