//! Start and end tags: nesting, the facts taken from `<title>` and `<body>`, and the raw-text
//! elements whose content is skipped.

use crate::bytes::{collapse, find_ci, name_len, tag_end};
use crate::scan::{Open, Scanner};
use crate::{DocumentKind, HtmlError, MalformedKind};

/// Elements that never have an end tag.
const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

/// Elements whose content is raw text and is skipped, not parsed.
const RAW_TEXT_ELEMENTS: &[&str] = &["script", "style"];

impl Scanner<'_> {
    pub(crate) fn end_tag(&mut self, start: usize) -> Result<(), HtmlError> {
        let name_start = start + 2;
        let name_end = name_len(self.bytes(), name_start);
        let end = tag_end(self.bytes(), start).ok_or_else(|| self.unterminated(start))?;
        if name_end == 0 {
            // `</>` or `</ ` is not an end tag; the bytes are text.
            self.pos = start + 1;
            return Ok(());
        }
        let found = self.src[name_start..name_start + name_end].to_ascii_lowercase();
        let Some(open) = self.stack.pop() else {
            return Err(self.fault(start, MalformedKind::UnexpectedEndTag { found }));
        };
        if open.name != found {
            return Err(self.fault(
                start,
                MalformedKind::MismatchedEndTag {
                    expected: open.name,
                    found,
                },
            ));
        }
        if open.name == "title" && self.title.is_none() {
            if let Some(from) = open.title_start {
                self.title = Some(collapse(&self.src[from..start]));
            }
        }
        self.pos = end + 1;
        Ok(())
    }

    pub(crate) fn start_tag(&mut self, start: usize) -> Result<(), HtmlError> {
        let len = name_len(self.bytes(), start + 1);
        let name = self.src[start + 1..start + 1 + len].to_ascii_lowercase();
        let end = tag_end(self.bytes(), start).ok_or_else(|| self.unterminated(start))?;
        let self_closing = self.bytes()[end - 1] == b'/';
        self.note_start(&name);
        self.pos = end + 1;
        if self_closing || VOID_ELEMENTS.contains(&name.as_str()) {
            return Ok(());
        }
        if RAW_TEXT_ELEMENTS.contains(&name.as_str()) {
            return self.skip_raw_text(&name, end + 1);
        }
        let title_start = (name == "title").then_some(end + 1);
        self.stack.push(Open {
            name,
            offset: start,
            title_start,
        });
        Ok(())
    }

    /// Records what a start tag contributes: the document kind and a body child.
    fn note_start(&mut self, name: &str) {
        if self.kind.is_none() {
            self.kind = Some(if name == "html" {
                DocumentKind::Html
            } else {
                DocumentKind::Fragment
            });
        }
        if self.stack.last().is_some_and(|o| o.name == "body") {
            self.body_children += 1;
        }
    }

    /// Jumps over the content of a raw-text element to the end of its end tag.
    fn skip_raw_text(&mut self, name: &str, from: usize) -> Result<(), HtmlError> {
        let close = format!("</{name}");
        let at = find_ci(self.bytes(), from, close.as_bytes());
        match at.and_then(|at| tag_end(self.bytes(), at)) {
            Some(end) => {
                self.pos = end + 1;
                Ok(())
            }
            None => Err(self.fault(
                from,
                MalformedKind::UnterminatedRawText {
                    name: name.to_string(),
                },
            )),
        }
    }
}
