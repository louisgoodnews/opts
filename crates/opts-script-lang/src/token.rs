//! Tokens: the words and signs of a script, also used for highlighting.

use crate::Span;

/// A reserved word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keyword {
    /// `script`
    Script,
    /// `let`
    Let,
    /// `on`
    On,
    /// `if`
    If,
    /// `else`
    Else,
    /// `while`
    While,
    /// `and`
    And,
    /// `or`
    Or,
    /// `not`
    Not,
    /// `true`
    True,
    /// `false`
    False,
    /// A word kept for a later slice (`match`, `emit`, `for`, `show`, `warn`).
    Reserved(&'static str),
}

impl Keyword {
    /// The keyword spelled `word`, if it is one.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        Some(match word {
            "script" => Self::Script,
            "let" => Self::Let,
            "on" => Self::On,
            "if" => Self::If,
            "else" => Self::Else,
            "while" => Self::While,
            "and" => Self::And,
            "or" => Self::Or,
            "not" => Self::Not,
            "true" => Self::True,
            "false" => Self::False,
            "match" => Self::Reserved("match"),
            "emit" => Self::Reserved("emit"),
            "for" => Self::Reserved("for"),
            "show" => Self::Reserved("show"),
            "warn" => Self::Reserved("warn"),
            _ => return None,
        })
    }
}

/// The kind and content of a token.
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    /// A name.
    Ident(String),
    /// A reserved word.
    Keyword(Keyword),
    /// A whole number.
    Int(i64),
    /// A number with a decimal point.
    Float(f64),
    /// A string literal, escapes resolved.
    Str(String),
    /// A sign such as `{` or `<=`.
    Punct(&'static str),
    /// A `//` comment up to the end of its line.
    Comment,
    /// The end of the source.
    End,
}

/// One token and its position.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    /// What the token is.
    pub kind: TokenKind,
    /// Where it is.
    pub span: Span,
}
