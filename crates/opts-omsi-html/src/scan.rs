//! The scanner: walks the decoded text once, tracking open elements and the facts the reader
//! reports. Start and end tags are handled in `tags.rs`.

use crate::bytes::{find, line_at, tag_end};
use crate::{DocumentKind, HtmlDocument, HtmlError, MalformedKind};

/// One open element on the stack.
pub(crate) struct Open {
    pub(crate) name: String,
    pub(crate) offset: usize,
    /// Byte offset just after the start tag, kept only for `<title>`.
    pub(crate) title_start: Option<usize>,
}

/// Scan state. The fields are shared with `tags.rs`, which holds the tag handlers.
pub(crate) struct Scanner<'a> {
    pub(crate) src: &'a str,
    pub(crate) pos: usize,
    pub(crate) stack: Vec<Open>,
    pub(crate) kind: Option<DocumentKind>,
    pub(crate) doctype: bool,
    pub(crate) title: Option<String>,
    pub(crate) body_children: usize,
}

impl<'a> Scanner<'a> {
    pub(crate) fn new(src: &'a str) -> Self {
        Self {
            src,
            pos: 0,
            stack: Vec::new(),
            kind: None,
            doctype: false,
            title: None,
            body_children: 0,
        }
    }

    pub(crate) fn bytes(&self) -> &'a [u8] {
        self.src.as_bytes()
    }

    pub(crate) fn fault(&self, offset: usize, kind: MalformedKind) -> HtmlError {
        HtmlError::Malformed {
            line: line_at(self.src, offset),
            kind,
        }
    }

    pub(crate) fn unterminated(&self, start: usize) -> HtmlError {
        self.fault(start, MalformedKind::UnterminatedTag)
    }

    pub(crate) fn run(&mut self) -> Result<(), HtmlError> {
        while self.pos < self.bytes().len() {
            if self.bytes()[self.pos] != b'<' {
                self.pos += 1;
                continue;
            }
            self.markup()?;
        }
        Ok(())
    }

    /// Handles the markup that starts at `self.pos` (a `<`). A `<` that starts no tag (a bare
    /// `<` followed by a space) is text and advances by one byte.
    fn markup(&mut self) -> Result<(), HtmlError> {
        let start = self.pos;
        let b = self.bytes();
        if b[start..].starts_with(b"<!--") {
            return self.comment(start);
        }
        if b[start..].starts_with(b"<!") || b[start..].starts_with(b"<?") {
            return self.declaration(start);
        }
        if b.get(start + 1) == Some(&b'/') {
            return self.end_tag(start);
        }
        if b.get(start + 1).is_some_and(u8::is_ascii_alphabetic) {
            return self.start_tag(start);
        }
        self.pos += 1;
        Ok(())
    }

    fn comment(&mut self, start: usize) -> Result<(), HtmlError> {
        match find(self.bytes(), start + 4, b"-->") {
            Some(end) => {
                self.pos = end + 3;
                Ok(())
            }
            None => Err(self.fault(start, MalformedKind::UnterminatedComment)),
        }
    }

    fn declaration(&mut self, start: usize) -> Result<(), HtmlError> {
        let end = tag_end(self.bytes(), start).ok_or_else(|| self.unterminated(start))?;
        let head_end = end.min(start + 9);
        if self.bytes()[start..head_end].eq_ignore_ascii_case(b"<!doctype") {
            self.doctype = true;
        }
        self.pos = end + 1;
        Ok(())
    }

    /// After the scan: an element still open is an error; no element at all is an error.
    pub(crate) fn finish(self) -> Result<HtmlDocument, HtmlError> {
        if let Some(open) = self.stack.last() {
            return Err(self.fault(
                open.offset,
                MalformedKind::UnclosedElement {
                    name: open.name.clone(),
                },
            ));
        }
        let kind = self.kind.ok_or(HtmlError::NoElement)?;
        Ok(HtmlDocument {
            kind,
            doctype: self.doctype,
            title: self.title,
            body_children: self.body_children,
        })
    }
}
