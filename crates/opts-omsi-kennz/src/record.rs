//! Parsing of one `.kennz` line into a [`KennzRecord`].

use crate::{Brace, KennzError, KennzRecord};

/// The byte that starts every record (observed in every record of the sample).
const MARKER: u8 = 0x80;

/// Parses one line (without its line end) as a record.
pub(crate) fn parse_record(body: &[u8], line: usize) -> Result<KennzRecord, KennzError> {
    let rest = strip_marker(body, line)?;
    let (code, brace, tail) = parse_code_and_brace(rest, line)?;
    let (number, after_digits) = parse_number(tail, line)?;
    let suffix = parse_letters(after_digits, line)?;
    Ok(KennzRecord {
        line,
        code,
        brace,
        number,
        suffix,
    })
}

/// Checks the marker and the printable-ASCII rule, and returns the bytes after the marker.
fn strip_marker(body: &[u8], line: usize) -> Result<&[u8], KennzError> {
    let Some((&first, rest)) = body.split_first() else {
        return Err(KennzError::Record {
            line,
            reason: "the line is empty",
        });
    };
    if first != MARKER {
        return Err(KennzError::Record {
            line,
            reason: "the line does not start with the record marker",
        });
    }
    if let Some(&bad) = rest.iter().find(|&&b| !(0x20..=0x7E).contains(&b)) {
        return Err(KennzError::Encoding {
            line,
            reason: if bad >= 0x80 {
                "a byte above 0x7F after the marker"
            } else {
                "a control byte after the marker"
            },
        });
    }
    Ok(rest)
}

/// Reads the two-character code field and the brace; returns the rest after the brace.
fn parse_code_and_brace(rest: &[u8], line: usize) -> Result<(String, Brace, &[u8]), KennzError> {
    if rest.len() < 3 {
        return Err(KennzError::Record {
            line,
            reason: "the line ends before the brace",
        });
    }
    let code_bytes = &rest[..2];
    if !code_bytes
        .iter()
        .all(|b| b.is_ascii_alphabetic() || *b == b' ')
    {
        return Err(KennzError::Record {
            line,
            reason: "the code field holds a character other than a letter or a space",
        });
    }
    let brace = match rest[2] {
        b'{' => Brace::Open,
        b'}' => Brace::Close,
        _ => {
            return Err(KennzError::Record {
                line,
                reason: "no brace after the code field",
            })
        }
    };
    let code = String::from_utf8_lossy(code_bytes).into_owned();
    Ok((code, brace, skip_spaces(&rest[3..])))
}

/// Reads the number (one to nine digits); returns it and the rest of the line after the digits.
fn parse_number(tail: &[u8], line: usize) -> Result<(u32, &[u8]), KennzError> {
    let digits_len = tail.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits_len == 0 {
        return Err(KennzError::Record {
            line,
            reason: "no number after the brace",
        });
    }
    if digits_len > 9 {
        return Err(KennzError::Record {
            line,
            reason: "the number has more than nine digits",
        });
    }
    let (digits, after_digits) = tail.split_at(digits_len);
    let number = digits
        .iter()
        .fold(0u32, |acc, d| acc * 10 + u32::from(d - b'0'));
    Ok((number, after_digits))
}

/// Reads the one- or two-letter code after the number, which must be followed by spaces only.
fn parse_letters(after_digits: &[u8], line: usize) -> Result<String, KennzError> {
    if after_digits.is_empty() {
        return Err(KennzError::Record {
            line,
            reason: "the line ends before the letter code",
        });
    }
    if !after_digits.starts_with(b" ") {
        return Err(KennzError::Record {
            line,
            reason: "the number and the letter code are not separated by a space",
        });
    }
    let after_spaces = skip_spaces(after_digits);
    let letters_len = after_spaces
        .iter()
        .take_while(|b| b.is_ascii_alphabetic())
        .count();
    if !(1..=2).contains(&letters_len) {
        return Err(KennzError::Record {
            line,
            reason: "the letter code is not one or two letters",
        });
    }
    let (letters, trailing) = after_spaces.split_at(letters_len);
    if !trailing.iter().all(|b| *b == b' ') {
        return Err(KennzError::Record {
            line,
            reason: "unexpected text after the letter code",
        });
    }
    Ok(String::from_utf8_lossy(letters).into_owned())
}

/// The slice after any leading spaces.
fn skip_spaces(bytes: &[u8]) -> &[u8] {
    let skipped = bytes.iter().take_while(|b| **b == b' ').count();
    &bytes[skipped..]
}
