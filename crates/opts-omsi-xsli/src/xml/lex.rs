//! Lexical helpers of the XML reader: element names, start-tag attributes and error positions.

use super::{Parser, XmlError};

impl Parser<'_> {
    /// Reads an element name. Names use ASCII letters, digits, `_`, `-`, `.` and `:`.
    pub(super) fn name(&mut self) -> Result<String, XmlError> {
        let rest = self.rest();
        let len = rest
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b':'))
            .count();
        let first_ok = rest
            .as_bytes()
            .first()
            .is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_');
        if len == 0 || !first_ok {
            if rest.is_empty() {
                return Err(XmlError::UnexpectedEnd);
            }
            return Err(self.malformed("expected an element name"));
        }
        let name = rest.get(..len).unwrap_or("").to_owned();
        self.pos += len;
        Ok(name)
    }

    pub(super) fn skip_space(&mut self) {
        let len = self
            .rest()
            .bytes()
            .take_while(|b| b.is_ascii_whitespace())
            .count();
        self.pos += len;
    }

    /// Reads the attributes up to the end of the start tag. Returns true for `/>`.
    pub(super) fn attributes(&mut self) -> Result<bool, XmlError> {
        loop {
            let before = self.pos;
            self.skip_space();
            let rest = self.rest();
            if rest.is_empty() {
                return Err(XmlError::UnexpectedEnd);
            }
            if rest.starts_with("/>") {
                self.pos += 2;
                return Ok(true);
            }
            if rest.starts_with('>') {
                self.pos += 1;
                return Ok(false);
            }
            if self.pos == before {
                return Err(self.malformed("expected a space before an attribute"));
            }
            self.name()?;
            self.skip_space();
            if !self.rest().starts_with('=') {
                return Err(self.malformed("expected '=' after an attribute name"));
            }
            self.pos += 1;
            self.skip_space();
            let quote = match self.rest().as_bytes().first() {
                Some(b'"') => '"',
                Some(b'\'') => '\'',
                Some(_) => return Err(self.malformed("attribute value is not quoted")),
                None => return Err(XmlError::UnexpectedEnd),
            };
            let body = self.rest().get(1..).unwrap_or("");
            let close = body.find(quote).ok_or(XmlError::UnexpectedEnd)?;
            let value = body.get(..close).unwrap_or("");
            if value.contains('<') {
                return Err(self.malformed("'<' inside an attribute value"));
            }
            self.pos += close + 2;
        }
    }

    pub(super) fn malformed(&self, reason: &'static str) -> XmlError {
        XmlError::Malformed {
            offset: self.pos,
            reason,
        }
    }
}
