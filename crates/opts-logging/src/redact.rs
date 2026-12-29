//! Redaction helpers for sensitive keys in log events and text (ISS-152 story L).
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
mod tests {
    use super::*;

    #[test]
    fn sensitive_keys_are_matched_case_insensitively() {
        assert!(is_sensitive_key("api_TOKEN", &[]));
        assert!(is_sensitive_key("db_password", &[]));
        assert!(is_sensitive_key("custom_pin", &["PIN".to_owned()]));
        assert!(!is_sensitive_key("vehicle_id", &[]));
    }

    #[test]
    fn redact_value_and_text_hide_secrets() {
        assert_eq!(redact_value("token", "abc", &[]), REDACTED);
        assert_eq!(redact_value("map", "grundorf", &[]), "grundorf");
        let line = redact_text("map=grundorf api_key=xyz user=driver", &[]);
        assert_eq!(line, "map=grundorf api_key=[redacted] user=driver");
    }
}
