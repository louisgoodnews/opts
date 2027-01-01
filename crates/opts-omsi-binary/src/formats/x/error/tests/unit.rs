//! Unit tests of `opts-omsi-binary/src/formats/x/error.rs`.

use super::*;

#[test]
fn test_error_display() {
    let err = XParseError::TruncatedHeader(10);
    assert_eq!(
        err.to_string(),
        "truncated header: expected 16 bytes, found 10"
    );

    let err = XParseError::InvalidMagic(*b"ABCD");
    assert_eq!(
        err.to_string(),
        "invalid magic: expected b\"xof \", found [65, 66, 67, 68]"
    );

    let err = XParseError::UnsupportedFormat("bin ".to_string());
    assert_eq!(err.to_string(), "unsupported DirectX format: bin ");
}
