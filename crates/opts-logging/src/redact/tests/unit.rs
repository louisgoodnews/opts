//! Unit tests of `opts-logging/src/redact.rs`.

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
