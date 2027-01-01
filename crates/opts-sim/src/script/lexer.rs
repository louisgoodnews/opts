//! Tokeniser of `.osc` scripts: comments, quoted strings and whitespace-separated words.

/// One script token with the 1-based line it started on.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    /// The token text; for string literals the text between the quotes.
    pub text: String,
    /// `true` for `"quoted"` string literals.
    pub is_string: bool,
    /// Source line (1-based).
    pub line: usize,
}

/// Splits `source` into tokens. A `'` starts a comment that runs to the end of the line (also
/// after code); `"…"` is one token (strings cannot contain `'`, `osc.md`).
#[must_use]
pub fn tokenize(source: &str) -> Vec<Token> {
    let mut out = Vec::new();
    for (n, raw) in source.lines().enumerate() {
        let line = n + 1;
        let mut chars = raw.chars().peekable();
        while let Some(&c) = chars.peek() {
            if c == '\'' {
                break;
            }
            if c.is_whitespace() || c == '\u{0}' {
                chars.next();
                continue;
            }
            if c == '"' {
                chars.next();
                let mut text = String::new();
                for ch in chars.by_ref() {
                    if ch == '"' {
                        break;
                    }
                    text.push(ch);
                }
                out.push(Token {
                    text,
                    is_string: true,
                    line,
                });
                continue;
            }
            let mut text = String::new();
            while let Some(&ch) = chars.peek() {
                if ch.is_whitespace() || ch == '\'' || ch == '"' {
                    break;
                }
                text.push(ch);
                chars.next();
            }
            out.push(Token {
                text,
                is_string: false,
                line,
            });
        }
    }
    out
}

#[cfg(test)]
#[path = "lexer/tests/unit.rs"]
mod tests;
