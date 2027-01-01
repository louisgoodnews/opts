//! Unit tests of `opts-omsi-vehicles/src/formats/vehicles/model/error.rs`.

use super::*;

#[test]
fn test_error_display() {
    let err = ModelParseError::MissingParameters {
        keyword: "mesh".to_string(),
        line: 12,
        expected: 1,
        found: 0,
    };
    assert_eq!(
        err.to_string(),
        "Keyword [mesh] at line 12 requires 1 parameters, but found 0"
    );
}
