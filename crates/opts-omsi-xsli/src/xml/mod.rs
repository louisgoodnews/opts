//! A small, strict XML reader for the subset the `.xsli` files use.
//!
//! Supported: an optional XML declaration, elements, attributes (parsed for syntax, then
//! discarded), text, and the five predefined entities plus numeric character references. Not
//! supported, and reported as [`XmlError::Unsupported`]: comments, CDATA sections, DOCTYPE,
//! processing instructions after the declaration, and any other entity. Nothing is guessed.

/// One element with its direct text and child elements.
mod entity;
mod lex;

use entity::decode_entities;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Element {
    /// The element name as written.
    pub(crate) name: String,
    /// The character data directly inside this element, entities decoded, concatenated.
    pub(crate) text: String,
    /// The child elements in document order.
    pub(crate) children: Vec<Element>,
}

/// Why the markup is not a readable document of the supported subset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum XmlError {
    /// The input ends inside an element, a tag, a declaration or an entity.
    UnexpectedEnd,
    /// The markup breaks the XML grammar at this byte offset.
    Malformed { offset: usize, reason: &'static str },
    /// A construct outside the supported subset at this byte offset.
    Unsupported { offset: usize, what: &'static str },
}

/// Parses a whole document into its root element.
pub(crate) fn parse_document(text: &str) -> Result<Element, XmlError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut parser = Parser {
        text,
        pos: 0,
        stack: Vec::new(),
        root: None,
    };
    parser.run()?;
    parser.root.ok_or(XmlError::UnexpectedEnd)
}

struct Parser<'a> {
    text: &'a str,
    pos: usize,
    stack: Vec<Element>,
    root: Option<Element>,
}

impl Parser<'_> {
    fn run(&mut self) -> Result<(), XmlError> {
        self.declaration()?;
        while self.pos < self.text.len() {
            let rest = self.rest();
            if rest.starts_with("<!") || rest.starts_with("<?") {
                return Err(XmlError::Unsupported {
                    offset: self.pos,
                    what: "comment, CDATA, DOCTYPE or processing instruction",
                });
            } else if rest.starts_with("</") {
                self.close_tag()?;
            } else if rest.starts_with('<') {
                self.open_tag()?;
            } else {
                self.character_data()?;
            }
        }
        if !self.stack.is_empty() {
            return Err(XmlError::UnexpectedEnd);
        }
        Ok(())
    }

    fn rest(&self) -> &str {
        self.text.get(self.pos..).unwrap_or("")
    }

    fn declaration(&mut self) -> Result<(), XmlError> {
        if self.rest().starts_with("<?xml") {
            let end = self.rest().find("?>").ok_or(XmlError::UnexpectedEnd)?;
            self.pos += end + 2;
        }
        Ok(())
    }

    fn attach(&mut self, element: Element) -> Result<(), XmlError> {
        match self.stack.last_mut() {
            Some(parent) => parent.children.push(element),
            None if self.root.is_none() => self.root = Some(element),
            None => {
                return Err(XmlError::Malformed {
                    offset: self.pos,
                    reason: "a second root element",
                })
            }
        }
        Ok(())
    }

    fn open_tag(&mut self) -> Result<(), XmlError> {
        let start = self.pos;
        self.pos += 1; // '<'
        let name = self.name()?;
        let self_closing = self.attributes()?;
        let element = Element {
            name,
            text: String::new(),
            children: Vec::new(),
        };
        if self_closing {
            self.attach(element)
        } else {
            if self.stack.is_empty() && self.root.is_some() {
                return Err(XmlError::Malformed {
                    offset: start,
                    reason: "content after the root",
                });
            }
            self.stack.push(element);
            Ok(())
        }
    }

    fn close_tag(&mut self) -> Result<(), XmlError> {
        let start = self.pos;
        self.pos += 2; // "</"
        let name = self.name()?;
        self.skip_space();
        if !self.rest().starts_with('>') {
            return Err(self.malformed("expected '>' after an end tag name"));
        }
        self.pos += 1;
        let element = self.stack.pop().ok_or(XmlError::Malformed {
            offset: start,
            reason: "an end tag without a start tag",
        })?;
        if element.name != name {
            return Err(XmlError::Malformed {
                offset: start,
                reason: "mismatched end tag",
            });
        }
        if self.stack.is_empty() {
            self.root = Some(element);
            Ok(())
        } else {
            self.attach(element)
        }
    }

    fn character_data(&mut self) -> Result<(), XmlError> {
        let end = self.rest().find('<').unwrap_or(self.rest().len());
        let raw = self.rest().get(..end).unwrap_or("");
        let decoded = decode_entities(raw, self.pos)?;
        match self.stack.last_mut() {
            Some(current) => current.text.push_str(&decoded),
            None if decoded.trim().is_empty() => {}
            None => return Err(self.malformed("text outside the root element")),
        }
        self.pos += end;
        Ok(())
    }
}
