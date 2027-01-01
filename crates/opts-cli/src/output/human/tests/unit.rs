//! Unit tests of `opts-cli/src/output/human.rs`.

use serde_json::json;

use super::*;

#[test]
fn objects_print_as_key_value_lines() {
    let s = format_result(
        "state",
        &json!({"app_state": "InGame", "fps": 60.5, "camera": {"mode": "free"}}),
    );
    assert!(s.contains("app_state: InGame"));
    assert!(s.contains("camera:\n  mode: free"));
}

#[test]
fn ok_results_collapse() {
    assert_eq!(format_result("x", &Value::Null), "ok");
    assert_eq!(format_result("x", &json!({"ok": true})), "ok");
}

#[test]
fn log_lines_are_one_per_row() {
    let v = json!({"lines": [{"ts": "10:00:00", "level": "WARN", "target": "t", "message": "m"}]});
    assert!(format_result("log.tail", &v).contains("10:00:00 WARN  t m"));
}

#[test]
fn errors_show_code_and_data() {
    let e = RpcError::new(1004, "no such entity").with_data(json!({"id": 9}));
    assert_eq!(format_error(&e), "error 1004: no such entity\n  {\"id\":9}");
}
