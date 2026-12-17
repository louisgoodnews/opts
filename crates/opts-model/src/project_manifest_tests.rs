//! Tests of the project manifest: round trip, name and ID checks.

use super::*;

#[test]
fn new_manifest_round_trips() {
    let manifest = ProjectManifest::new("Test map").expect("valid name");
    let text = manifest.to_toml().expect("writes");
    assert!(text.contains("next_free_id = 1"), "{text}");
    assert_eq!(ProjectManifest::from_toml(&text).expect("reads"), manifest);
}

#[test]
fn empty_name_is_refused() {
    assert_eq!(ProjectManifest::new("  "), Err(ManifestError::EmptyName));
}

#[test]
fn next_free_id_above_i64_max_is_refused_on_read_and_write() {
    let text = "name = \"x\"\nnext_free_id = 9223372036854775808\n";
    assert!(ProjectManifest::from_toml(text).is_err());
    let mut manifest = ProjectManifest::new("x").expect("valid name");
    manifest.next_free_id = 0;
    assert_eq!(manifest.to_toml(), Err(ManifestError::IdOutOfRange(0)));
}

#[test]
fn missing_schema_reads_as_current() {
    let manifest = ProjectManifest::from_toml("name = \"x\"\n").expect("reads");
    assert_eq!(manifest.schema, PROJECT_SCHEMA);
    assert_eq!(manifest.next_free_id, 1);
}
