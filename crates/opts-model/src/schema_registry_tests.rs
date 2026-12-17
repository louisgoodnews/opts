//! Coverage: the registry lists exactly the keys that the serialised native structs produce.

use std::collections::BTreeSet;

use super::*;
use crate::native_tile::{NativeObject, NativeTile};
use crate::project_manifest::ProjectManifest;

/// The `(table, key)` pairs of a serialised document; `[[object]]` arrays are flattened to `"object"`.
fn key_paths(text: &str) -> BTreeSet<(String, String)> {
    let value: toml::Table = toml::from_str(text).expect("serialised text parses");
    let mut out = BTreeSet::new();
    for (key, val) in &value {
        match val {
            toml::Value::Array(items) if key == "object" => {
                for item in items {
                    if let Some(table) = item.as_table() {
                        out.extend(table.keys().map(|k| (key.clone(), k.clone())));
                    }
                }
            }
            _ => {
                out.insert((String::new(), key.clone()));
            }
        }
    }
    out
}

fn registry_paths(kind: &str) -> BTreeSet<(String, String)> {
    let entry = entry(kind).expect("kind is registered");
    entry
        .keys
        .iter()
        .map(|(t, k)| ((*t).to_string(), (*k).to_string()))
        .collect()
}

/// A tile with every optional key present, so that the output shows the whole schema.
fn full_tile() -> NativeTile {
    NativeTile {
        objects: vec![NativeObject {
            id_code: 1,
            sco_file: "scenery/a.sco".into(),
            position: [1.0, 2.0, 3.0],
            heading_deg: 90.0,
            pitch_deg: Some(1.0),
            roll_deg: Some(2.0),
            flag: 1,
            string_vars: vec!["x".into()],
        }],
        ..NativeTile::default()
    }
}

#[test]
fn tile_registry_matches_serialised_keys() {
    let text = full_tile().to_toml().expect("writes");
    assert_eq!(key_paths(&text), registry_paths("tile"));
}

#[test]
fn project_registry_matches_serialised_keys() {
    let text = ProjectManifest::new("p")
        .expect("valid")
        .to_toml()
        .expect("writes");
    assert_eq!(key_paths(&text), registry_paths("project"));
}

#[test]
fn registry_versions_are_the_current_schemas() {
    assert_eq!(entry("tile").map(|e| e.version), Some(NATIVE_TILE_SCHEMA));
    assert_eq!(entry("project").map(|e| e.version), Some(PROJECT_SCHEMA));
    assert!(entry("unknown").is_none());
}
