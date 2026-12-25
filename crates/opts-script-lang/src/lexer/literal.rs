//! Number and string literals.

use super::Lexer;
use crate::{ErrorCode, Span, TokenKind};

impl Lexer<'_> {
    pub(super) fn number(&mut self, start: Span) -> Option<TokenKind> {
        self.eat_while(|c| c.is_ascii_digit());
        let mut after_point = self.rest().chars();
        let is_float = after_point.next() == Some('.')
            && after_point.next().is_some_and(|c| c.is_ascii_digit());
        if is_float {
            self.bump();
            self.eat_while(|c| c.is_ascii_digit());
        }
        let text = &self.source[start.start..self.pos];
        let kind = if is_float {
            let value = text.parse::<f64>().ok().filter(|v| v.is_finite());
            value.map(TokenKind::Float)
        } else {
            text.parse::<i64>().ok().map(TokenKind::Int)
        };
        if kind.is_none() {
            let message = format!("number `{text}` is too large");
            self.report(start, ErrorCode::InvalidNumber, message);
        }
        kind
    }

    pub(super) fn string(&mut self, start: Span) -> Option<TokenKind> {
        self.bump();
        let mut value = String::new();
        loop {
            let at = self.here();
            match self.peek() {
                None | Some('\n') => {
                    let message = "string is not closed on this line".to_owned();
                    self.report(start, ErrorCode::UnterminatedString, message);
                    return None;
                }
                Some('"') => {
                    self.bump();
                    return Some(TokenKind::Str(value));
                }
                Some('\\') => {
                    self.bump();
                    value.extend(self.escape(at));
                }
                Some(other) => {
                    self.bump();
                    value.push(other);
                }
            }
        }
    }

    fn escape(&mut self, at: Span) -> Option<char> {
        let resolved = match self.peek() {
            Some('n') => '\n',
            Some('"') => '"',
            Some('\\') => '\\',
            _ => {
                let message = "unknown escape; use \\n, \\\" or \\\\".to_owned();
                self.report(at, ErrorCode::UnexpectedCharacter, message);
                return None;
            }
        };
        self.bump();
        Some(resolved)
    }
}
