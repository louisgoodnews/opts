//! Unit tests of `opts-omsi-vehicles/src/formats/vehicles/error.rs`.

use super::*;

#[test]
fn test_error_display() {
    let err = PathsParseError::MissingParameters {
        keyword: "pathpnt".to_string(),
        line: 10,
        expected: 3,
        found: 1,
    };
    assert_eq!(
        err.to_string(),
        "Keyword [pathpnt] at line 10 requires 3 parameters, but found 1"
    );
}
