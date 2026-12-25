//! The lexer: source text to tokens with spans.

use crate::{Diagnostic, ErrorCode, Keyword, Severity, Span, Token, TokenKind};

mod literal;

const PUNCT: [&str; 19] = [
    "==", "!=", "<=", ">=", "{", "}", "(", ")", ".", ",", ":", "+", "-", "*", "/", "%", "=", "<",
    ">",
];

pub(crate) struct Lexer<'a> {
    file: &'a str,
    source: &'a str,
    pos: usize,
    line: u32,
    column: u32,
    diagnostics: Vec<Diagnostic>,
}

/// Splits `source` into tokens, comments included, ending with [`TokenKind::End`]. `file` only
/// names the script in diagnostics. Bad input is reported and skipped.
#[must_use]
pub fn lex(file: &str, source: &str) -> (Vec<Token>, Vec<Diagnostic>) {
    let mut lexer = Lexer {
        file,
        source,
        pos: 0,
        line: 1,
        column: 1,
        diagnostics: Vec::new(),
    };
    if source.starts_with('\u{feff}') {
        lexer.pos = '\u{feff}'.len_utf8();
    }
    let mut tokens = Vec::new();
    loop {
        lexer.eat_while(char::is_whitespace);
        let start = lexer.here();
        let Some(first) = lexer.peek() else {
            tokens.push(Token {
                kind: TokenKind::End,
                span: start,
            });
            return (tokens, lexer.diagnostics);
        };
        if let Some(kind) = lexer.token(first, start) {
            let span = Span {
                end: lexer.pos,
                ..start
            };
            tokens.push(Token { kind, span });
        }
    }
}

impl Lexer<'_> {
    fn rest(&self) -> &str {
        &self.source[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let next = self.peek()?;
        self.pos += next.len_utf8();
        if next == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        Some(next)
    }

    fn eat_while(&mut self, keep: impl Fn(char) -> bool) {
        while self.peek().is_some_and(&keep) {
            self.bump();
        }
    }

    fn here(&self) -> Span {
        Span {
            start: self.pos,
            end: self.pos,
            line: self.line,
            column: self.column,
        }
    }

    fn report(&mut self, at: Span, code: ErrorCode, message: String) {
        self.diagnostics.push(Diagnostic {
            file: self.file.to_owned(),
            line: at.line,
            column: at.column,
            severity: Severity::Error,
            code,
            message,
        });
    }

    fn token(&mut self, first: char, start: Span) -> Option<TokenKind> {
        if self.rest().starts_with("//") {
            self.eat_while(|c| c != '\n');
            return Some(TokenKind::Comment);
        }
        if first.is_alphabetic() || first == '_' {
            self.eat_while(|c| c.is_alphanumeric() || c == '_');
            let word = &self.source[start.start..self.pos];
            return Some(
                Keyword::from_word(word)
                    .map_or_else(|| TokenKind::Ident(word.to_owned()), TokenKind::Keyword),
            );
        }
        if first.is_ascii_digit() {
            return self.number(start);
        }
        if first == '"' {
            return self.string(start);
        }
        let sign = PUNCT.iter().find(|p| self.rest().starts_with(**p));
        if let Some(sign) = sign {
            sign.chars().for_each(|_| {
                self.bump();
            });
            return Some(TokenKind::Punct(sign));
        }
        self.bump();
        let message = format!("unknown character `{first}`");
        self.report(start, ErrorCode::UnexpectedCharacter, message);
        None
    }
}
