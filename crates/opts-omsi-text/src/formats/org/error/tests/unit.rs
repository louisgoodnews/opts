//! Unit tests of `opts-omsi-text/src/formats/org/error.rs`.

use super::*;

#[test]
fn test_error_display() {
    assert_eq!(
        OrgParseError::EmptyPool.to_string(),
        "Registration pool is empty"
    );
    assert_eq!(
        OrgParseError::DecodeError("invalid utf8".to_string()).to_string(),
        "Failed to decode text: invalid utf8"
    );
}
