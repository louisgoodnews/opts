//! Bounds-checked little-endian cursor over a byte slice.
//!
//! Every read checks the remaining length before touching the input and returns a
//! [`CursorError`] instead of panicking, so a truncated binary file is an ordinary error.
//! The cursor borrows its input and allocates only for owned UTF-16 strings.

use thiserror::Error;

/// Failure of a cursor read. `offset` is the byte position at which the failed read started;
/// the cursor does not advance on failure.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CursorError {
    /// The input ends before the read could take `needed` bytes.
    #[error("unexpected end of input at byte offset {offset}: needed {needed} bytes, {remaining} remain")]
    Eof {
        /// Byte offset of the failed read.
        offset: usize,
        /// Number of bytes the read asked for.
        needed: usize,
        /// Number of bytes left in the input.
        remaining: usize,
    },
    /// A length-prefixed string is not valid UTF-8.
    #[error("invalid UTF-8 string at byte offset {offset}")]
    Utf8 {
        /// Byte offset of the string's first byte.
        offset: usize,
    },
    /// A UTF-16 string has an odd byte count or an unpaired surrogate.
    #[error("invalid UTF-16 string at byte offset {offset}: {reason}")]
    Utf16 {
        /// Byte offset of the string's first byte.
        offset: usize,
        /// What is wrong with the string.
        reason: &'static str,
    },
}

/// Width of the length prefix of a length-prefixed string, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LenWidth {
    /// One-byte length prefix.
    U8,
    /// Two-byte little-endian length prefix.
    U16,
    /// Four-byte little-endian length prefix.
    U32,
}

/// A read position over a borrowed byte slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    /// Starts reading at the first byte of `bytes`.
    #[must_use]
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    /// Byte offset of the next read, from the start of the input.
    #[must_use]
    pub fn position(&self) -> usize {
        self.pos
    }

    /// Number of bytes after the current position.
    #[must_use]
    pub fn remaining(&self) -> usize {
        self.bytes.len() - self.pos
    }

    /// Reads `n` bytes and returns them borrowed from the input.
    ///
    /// # Errors
    /// [`CursorError::Eof`] if fewer than `n` bytes remain.
    pub fn read_bytes(&mut self, n: usize) -> Result<&'a [u8], CursorError> {
        if n > self.remaining() {
            return Err(self.eof(n));
        }
        let start = self.pos;
        self.pos += n;
        Ok(&self.bytes[start..self.pos])
    }

    /// Reads one byte.
    ///
    /// # Errors
    /// [`CursorError::Eof`] at the end of the input.
    pub fn read_u8(&mut self) -> Result<u8, CursorError> {
        Ok(self.array::<1>()?[0])
    }

    /// Reads a little-endian `u16`.
    ///
    /// # Errors
    /// [`CursorError::Eof`] if fewer than 2 bytes remain.
    pub fn read_u16(&mut self) -> Result<u16, CursorError> {
        Ok(u16::from_le_bytes(self.array()?))
    }

    /// Reads a little-endian `u32`.
    ///
    /// # Errors
    /// [`CursorError::Eof`] if fewer than 4 bytes remain.
    pub fn read_u32(&mut self) -> Result<u32, CursorError> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    /// Reads a little-endian `i32`.
    ///
    /// # Errors
    /// [`CursorError::Eof`] if fewer than 4 bytes remain.
    pub fn read_i32(&mut self) -> Result<i32, CursorError> {
        Ok(i32::from_le_bytes(self.array()?))
    }

    /// Reads a little-endian IEEE-754 `f32`.
    ///
    /// # Errors
    /// [`CursorError::Eof`] if fewer than 4 bytes remain.
    pub fn read_f32(&mut self) -> Result<f32, CursorError> {
        Ok(f32::from_le_bytes(self.array()?))
    }

    /// Reads a little-endian IEEE-754 `f64`.
    ///
    /// # Errors
    /// [`CursorError::Eof`] if fewer than 8 bytes remain.
    pub fn read_f64(&mut self) -> Result<f64, CursorError> {
        Ok(f64::from_le_bytes(self.array()?))
    }

    /// Reads a length prefix of `width`, then that many bytes as UTF-8.
    ///
    /// # Errors
    /// [`CursorError::Eof`] if the prefix or the string is truncated;
    /// [`CursorError::Utf8`] if the string bytes are not valid UTF-8.
    pub fn read_len_prefixed_str(&mut self, width: LenWidth) -> Result<&'a str, CursorError> {
        let len = match width {
            LenWidth::U8 => usize::from(self.read_u8()?),
            LenWidth::U16 => usize::from(self.read_u16()?),
            LenWidth::U32 => usize::try_from(self.read_u32()?).unwrap_or(usize::MAX),
        };
        let offset = self.pos;
        let raw = self.read_bytes(len)?;
        std::str::from_utf8(raw).map_err(|_| CursorError::Utf8 { offset })
    }

    /// Reads `byte_len` bytes as UTF-16LE code units and decodes them.
    ///
    /// `byte_len` is a byte count, not a unit count, so an odd value can be rejected.
    ///
    /// # Errors
    /// [`CursorError::Utf16`] for an odd `byte_len` or an unpaired surrogate;
    /// [`CursorError::Eof`] if fewer than `byte_len` bytes remain.
    pub fn read_utf16_str(&mut self, byte_len: usize) -> Result<String, CursorError> {
        let offset = self.pos;
        if !byte_len.is_multiple_of(2) {
            return Err(CursorError::Utf16 {
                offset,
                reason: "odd byte count",
            });
        }
        let raw = self.read_bytes(byte_len)?;
        let units = raw
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]));
        char::decode_utf16(units)
            .collect::<Result<String, _>>()
            .map_err(|_| CursorError::Utf16 {
                offset,
                reason: "unpaired surrogate",
            })
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], CursorError> {
        let mut out = [0u8; N];
        out.copy_from_slice(self.read_bytes(N)?);
        Ok(out)
    }

    fn eof(&self, needed: usize) -> CursorError {
        CursorError::Eof {
            offset: self.pos,
            needed,
            remaining: self.remaining(),
        }
    }
}
