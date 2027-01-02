//! Tokenizer for the binary (`bin `) DirectX `.x` variant.
//!
//! The binary stream is a sequence of 16-bit token codes (public DirectX file-format
//! documentation): names, strings, integer/float lists, punctuation and built-in type keywords.
//! It is converted to the same [`Token`] stream the text lexer produces, so the structural parser
//! does not care which encoding a file uses. List items become individual numbers; the implicit
//! separators of the binary encoding are not materialised (the parser skips them anyway).

use crate::cursor::{Cursor, CursorError};
use crate::formats::x::error::XParseError;
use crate::formats::x::lexer::{Token, TokenKind};

const NAME: u16 = 1;
const STRING: u16 = 2;
const INTEGER: u16 = 3;
const GUID: u16 = 5;
const INTEGER_LIST: u16 = 6;
const FLOAT_LIST: u16 = 7;
const OBRACE: u16 = 10;
const CBRACE: u16 = 11;
const COMMA: u16 = 19;
const SEMICOLON: u16 = 20;
const TEMPLATE: u16 = 31;
const ARRAY: u16 = 52;

/// Upper bound for a single list; guards against corrupt counts allocating gigabytes.
const MAX_LIST: usize = 50_000_000;

/// Reads go through the crate cursor; an end-of-input error keeps the offset of the failed read,
/// as the tokenizer always reported it.
impl From<CursorError> for XParseError {
    fn from(e: CursorError) -> Self {
        match &e {
            CursorError::Eof { offset, .. } => Self::UnexpectedEof(*offset),
            CursorError::Utf8 { offset } | CursorError::Utf16 { offset, .. } => {
                Self::UnexpectedToken {
                    offset: *offset,
                    expected: "valid text".into(),
                    found: e.to_string(),
                }
            }
        }
    }
}

fn keyword(code: u16) -> Option<&'static str> {
    Some(match code {
        40 => "WORD",
        41 => "DWORD",
        42 => "FLOAT",
        43 => "DOUBLE",
        44 => "CHAR",
        45 => "UCHAR",
        46 => "SWORD",
        47 => "SDWORD",
        48 => "VOID",
        49 => "STRING",
        50 => "UNICODE",
        51 => "CSTRING",
        ARRAY => "array",
        TEMPLATE => "template",
        _ => return None,
    })
}

/// Converts a binary `.x` payload (everything after the 16-byte header) into tokens.
///
/// # Errors
/// Returns [`XParseError::UnexpectedEof`] for truncated data and
/// [`XParseError::UnexpectedToken`] for unknown token codes or implausible list sizes.
pub fn tokenize_binary(bytes: &[u8], float_bits: u8) -> Result<Vec<Token>, XParseError> {
    let mut r = Cursor::new(bytes);
    let mut out = Vec::new();
    while r.remaining() > 0 {
        let at = r.position();
        let code = r.read_u16()?;
        let kind = match code {
            NAME => {
                let len = r.read_u32()? as usize;
                TokenKind::Ident(String::from_utf8_lossy(r.read_bytes(len)?).into_owned())
            }
            STRING => {
                let len = r.read_u32()? as usize;
                let s = String::from_utf8_lossy(r.read_bytes(len)?).into_owned();
                r.read_u16()?; // terminator: comma or semicolon
                TokenKind::String(s)
            }
            INTEGER => TokenKind::Number(r.read_u32()?.to_string()),
            GUID => {
                r.read_bytes(16)?;
                continue;
            }
            INTEGER_LIST | FLOAT_LIST => {
                let count = r.read_u32()? as usize;
                if count > MAX_LIST {
                    return Err(XParseError::UnexpectedToken {
                        offset: at,
                        expected: "plausible list length".into(),
                        found: count.to_string(),
                    });
                }
                for _ in 0..count {
                    let text = if code == INTEGER_LIST {
                        r.read_u32()?.to_string()
                    } else if float_bits == 64 {
                        (r.read_f64()? as f32).to_string()
                    } else {
                        r.read_f32()?.to_string()
                    };
                    out.push(Token::new(TokenKind::Number(text), at));
                }
                continue;
            }
            OBRACE => TokenKind::OpenBrace,
            CBRACE => TokenKind::CloseBrace,
            COMMA => TokenKind::Separator(','),
            SEMICOLON => TokenKind::Separator(';'),
            12..=18 => TokenKind::Separator(' '), // ( ) [ ] < > .
            c => match keyword(c) {
                Some(k) => TokenKind::Ident(k.to_owned()),
                None => {
                    return Err(XParseError::UnexpectedToken {
                        offset: at,
                        expected: "binary token code".into(),
                        found: format!("0x{c:04X}"),
                    })
                }
            },
        };
        out.push(Token::new(kind, at));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "binary/tests/unit.rs"]
mod tests;
