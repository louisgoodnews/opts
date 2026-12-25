//! The parser: tokens to syntax tree. This module holds the cursor and error recovery.

use crate::{lex, Diagnostic, ErrorCode, Keyword, Script, Severity, Span, Token, TokenKind};

mod expr;
mod operand;
mod script;
mod stmt;

/// The deepest nesting of blocks and expressions the parser accepts.
const MAX_DEPTH: usize = 64;

type Parsed<T> = Result<T, Box<Diagnostic>>;

struct Parser<'a> {
    file: &'a str,
    tokens: Vec<Token>,
    pos: usize,
    depth: usize,
    diagnostics: Vec<Diagnostic>,
}

/// Parses `source`; `file` only names the script in diagnostics.
///
/// # Errors
///
/// Returns every diagnostic found. Lexer errors are returned alone, so they cause no follow-on
/// parser errors.
pub fn parse(file: &str, source: &str) -> Result<Script, Vec<Diagnostic>> {
    let (mut tokens, diagnostics) = lex(file, source);
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    tokens.retain(|t| t.kind != TokenKind::Comment);
    let mut parser = Parser {
        file,
        tokens,
        pos: 0,
        depth: 0,
        diagnostics,
    };
    match parser.script() {
        Ok(script) if parser.diagnostics.is_empty() => Ok(script),
        Ok(_) => Err(parser.diagnostics),
        Err(last) => {
            parser.diagnostics.push(*last);
            Err(parser.diagnostics)
        }
    }
}

impl Parser<'_> {
    fn peek(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn bump(&mut self) -> Token {
        let token = self.peek().clone();
        self.pos = (self.pos + 1).min(self.tokens.len() - 1);
        token
    }

    fn at(&self, sign: &str) -> bool {
        matches!(self.peek().kind, TokenKind::Punct(p) if p == sign)
    }

    fn at_keyword(&self, keyword: Keyword) -> bool {
        self.peek().kind == TokenKind::Keyword(keyword)
    }

    fn eat(&mut self, sign: &str) -> bool {
        let found = self.at(sign);
        if found {
            self.bump();
        }
        found
    }

    /// Whether the next token is on the same line as the one just consumed.
    fn same_line(&self) -> bool {
        self.pos > 0 && self.tokens[self.pos - 1].span.line == self.peek().span.line
    }

    fn fail<T>(&self, at: Span, code: ErrorCode, message: impl Into<String>) -> Parsed<T> {
        Err(Box::new(Diagnostic {
            file: self.file.to_owned(),
            line: at.line,
            column: at.column,
            severity: Severity::Error,
            code,
            message: message.into(),
        }))
    }

    fn expected<T>(&self, what: &str) -> Parsed<T> {
        let message = format!("expected {what}");
        self.fail(self.peek().span, ErrorCode::ExpectedToken, message)
    }

    fn expect(&mut self, sign: &str) -> Parsed<Span> {
        if self.at(sign) {
            Ok(self.bump().span)
        } else {
            self.expected(&format!("`{sign}`"))
        }
    }

    fn enter(&mut self) -> Parsed<()> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            let message = "nested too deeply";
            return self.fail(self.peek().span, ErrorCode::TooDeep, message);
        }
        Ok(())
    }

    /// Records `error` and skips to the next line or the `}` that closes the current block.
    fn recover(&mut self, error: Diagnostic, from: usize) {
        self.diagnostics.push(error);
        let line = self.peek().span.line;
        let mut open = 0_usize;
        while self.peek().kind != TokenKind::End {
            let moved = self.pos > from;
            if open == 0 && (self.at("}") || (moved && self.peek().span.line > line)) {
                break;
            }
            if self.at("{") {
                open += 1;
            } else if self.at("}") {
                open -= 1;
            }
            self.bump();
        }
    }
}
