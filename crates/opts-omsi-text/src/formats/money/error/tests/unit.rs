//! Unit tests of `opts-omsi-text/src/formats/money/error.rs`.

use super::*;

#[test]
fn test_error_display() {
    assert_eq!(
        MoneyParseError::MissingCurrency.to_string(),
        "Missing [currency] definition in money system configuration"
    );
    let err = MoneyParseError::MissingParameters {
        keyword: "coin".to_string(),
        line: 42,
        expected: 2,
        found: 1,
    };
    assert_eq!(
        err.to_string(),
        "Keyword [coin] at line 42 requires 2 parameters, but found 1"
    );
}
