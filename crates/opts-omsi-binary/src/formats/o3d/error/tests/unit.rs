//! Unit tests of `opts-omsi-binary/src/formats/o3d/error.rs`.

use super::*;

#[test]
fn test_error_display() {
    let err = O3dParseError::Truncated {
        expected: 32,
        actual: 10,
    };
    assert_eq!(
        err.to_string(),
        "file truncated: expected at least 32 bytes, got 10"
    );

    let err = O3dParseError::UnsupportedVersion(99);
    assert_eq!(err.to_string(), "unsupported o3d version: 99");

    let err = O3dParseError::InvalidMagic(0x12, 0x34);
    assert_eq!(
        err.to_string(),
        "invalid magic: expected [0x84, 0x19], got [0x12, 0x34]"
    );

    let err = O3dParseError::IndexOutOfBounds {
        index: 10,
        count: 5,
    };
    assert_eq!(err.to_string(), "index out of bounds: 10 >= 5");
}
