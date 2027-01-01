//! Unit tests of `opts-bevy/src/control/params.rs`.

use serde_json::json;

use super::*;

#[test]
fn required_and_optional_parameters() {
    let p = json!({"key": "W", "n": 3, "x": 1.5, "on": true});
    assert_eq!(str_param(&p, "key").unwrap(), "W");
    assert_eq!(u64_param(&p, "n").unwrap(), 3);
    assert_eq!(f64_param(&p, "x").unwrap(), 1.5);
    assert!(bool_param(&p, "on").unwrap());
    assert_eq!(opt_str(&p, "none").unwrap(), None);
    assert_eq!(opt_u64(&p, "n").unwrap(), Some(3));
}

#[test]
fn errors_are_invalid_params() {
    let p = json!({"n": "three", "k": -1});
    assert!(str_param(&p, "missing")
        .unwrap_err()
        .message
        .contains("missing"));
    assert!(u64_param(&p, "n")
        .unwrap_err()
        .message
        .contains("non-negative"));
    assert!(u64_param(&p, "k").is_err());
    assert_eq!(f64_param(&Value::Null, "x").unwrap_err().code, -32602);
}
