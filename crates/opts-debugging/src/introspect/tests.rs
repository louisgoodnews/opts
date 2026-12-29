//! Unit tests for [`crate::introspect`].

use super::*;

#[test]
fn registry_collects_providers_in_sorted_order() {
    let mut reg = SnapshotRegistry::new();
    assert!(reg.is_empty());
    reg.register("zeta", || Snapshot::new().with("ok", true));
    reg.register("alpha", || {
        Snapshot::new()
            .with("count", 3_i64)
            .with("ratio", 0.5_f64)
            .with("label", "hi\n\"there\"")
    });
    assert_eq!(reg.len(), 2);

    let collected = reg.collect();
    let names: Vec<&str> = collected.keys().map(String::as_str).collect();
    assert_eq!(names, vec!["alpha", "zeta"]);
    assert_eq!(
        collected["alpha"].fields["label"],
        SnapshotValue::Text("hi\n\"there\"".to_owned())
    );
    let json = reg.collect_json();
    assert!(json.starts_with("{\"alpha\":{"));
    assert!(json.contains("\"label\":\"hi\\n\\\"there\\\"\""));
    assert!(json.contains("\"zeta\":{\"ok\":true}"));
}

#[test]
fn non_finite_float_serializes_as_null() {
    assert_eq!(SnapshotValue::Float(f64::NAN).to_json(), "null");
    assert_eq!(SnapshotValue::Float(f64::INFINITY).to_json(), "null");
}
