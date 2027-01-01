//! Unit tests of `opts-cli/src/run/dry_run.rs`.

use super::*;

#[test]
fn side_effects_follow_the_table_and_unknown_methods_count() {
    assert!(!has_side_effects("state"));
    assert!(!has_side_effects("ui.wait_for"));
    assert!(has_side_effects("sim.pause"));
    assert!(has_side_effects("capture.prune"));
    assert!(has_side_effects("no.such.method"));
}

#[test]
fn the_token_of_auth_is_never_printed() {
    let req = request("auth", &json!({"token": "s3cret"}));
    assert_eq!(req["params"]["token"], REDACTED);
    assert!(!req.to_string().contains("s3cret"));
    let plain = request("ping", &Value::Null);
    assert_eq!(plain["params"], Value::Null);
}

#[test]
fn json_is_one_document_with_the_request() {
    let text = render(OutputMode::Json, "sim.pause", &Value::Null).expect("text");
    let doc: Value = serde_json::from_str(&text).expect("json");
    assert_eq!(doc["dry_run"]["method"], "sim.pause");
    assert_eq!(doc["dry_run"]["side_effects"], true);
    assert_eq!(doc["dry_run"]["sent"], false);
}

#[test]
fn human_line_names_the_method_and_the_effects() {
    let text = render(OutputMode::Human, "state", &Value::Null).expect("text");
    assert_eq!(
        text,
        "dry run, not sent: state no parameters (side effects: no)"
    );
    let text = render(OutputMode::Human, "input.key", &json!({"key": "W"})).expect("text");
    assert!(text.starts_with("dry run, not sent: input.key {\"key\":\"W\"}"));
    assert!(text.ends_with("(side effects: yes)"));
}

#[test]
fn quiet_mode_prints_nothing() {
    assert_eq!(render(OutputMode::Quiet, "state", &Value::Null), None);
    assert_eq!(render_batch(OutputMode::Quiet, &[]), None);
}

#[test]
fn a_batch_is_one_json_array_of_requests() {
    let batch = [
        ("ping".to_string(), Value::Null),
        ("sim.pause".to_string(), Value::Null),
    ];
    let text = render_batch(OutputMode::Json, &batch).expect("text");
    let doc: Value = serde_json::from_str(&text).expect("json");
    assert_eq!(doc["dry_run"][1]["method"], "sim.pause");
    assert_eq!(doc["dry_run"].as_array().map(Vec::len), Some(2));
}
