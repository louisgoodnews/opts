//! Redaction helpers for sensitive keys in log events and text (OPTS-152 story L).
//!
//! Matches key names case-insensitively against [`DEFAULT_SENSITIVE_KEYS`] plus any
//! caller-supplied extra key fragments, replacing values with [`REDACTED`].

/// Replacement text written in place of sensitive values.
pub const REDACTED: &str = "[redacted]";

/// Default key fragments treated as sensitive (case-insensitive substring match).
pub const DEFAULT_SENSITIVE_KEYS: &[&str] = &[
    "token",
    "key",
    "secret",
    "password",
    "passwd",
    "auth",
    "credential",
    "cookie",
    "session",
];

/// Returns `true` when `key` matches a default or extra sensitive fragment.
#[must_use]
pub fn is_sensitive_key(key: &str, extra: &[String]) -> bool {
    let lower = key.to_ascii_lowercase();
    DEFAULT_SENSITIVE_KEYS.iter().any(|f| lower.contains(f))
        || extra
            .iter()
            .any(|f| !f.is_empty() && lower.contains(&f.to_ascii_lowercase()))
}

/// Returns [`REDACTED`] when `key` is sensitive, otherwise `value`.
#[must_use]
pub fn redact_value<'a>(key: &str, value: &'a str, extra: &[String]) -> &'a str {
    if is_sensitive_key(key, extra) {
        REDACTED
    } else {
        value
    }
}

/// Redacts `key=value` tokens in whitespace-separated log text for sensitive keys.
#[must_use]
pub fn redact_text(input: &str, extra: &[String]) -> String {
    let mut out = String::with_capacity(input.len());
    for (i, token) in input.split(' ').enumerate() {
        if i > 0 {
            out.push(' ');
        }
        if let Some((k, _)) = token.split_once('=') {
            if is_sensitive_key(k, extra) {
                out.push_str(k);
                out.push('=');
                out.push_str(REDACTED);
                continue;
            }
        }
        out.push_str(token);
    }
    out
}

#[cfg(test)]
#[path = "redact/tests/unit.rs"]
mod tests;
