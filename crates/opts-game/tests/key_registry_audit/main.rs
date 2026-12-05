//! Source audit of the key reads (M-0142): every `KeyCode::` in the production sources of the
//! crates is a table that defines or names keys, or is listed in `fixed_keys.txt` with the reason
//! it stays fixed. The driving, gear, camera, viewpoint-editor and pause keys read the action
//! registry (`opts_bevy::action_keys`) instead, so a new hard-wired read fails here.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use scan::{collect, key_reads, parse_listed};

mod scan;

const FIXED: &str = include_str!("fixed_keys.txt");

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("the workspace root")
}

#[test]
fn every_key_read_is_a_registry_table_or_listed_as_fixed() {
    let root = root();
    let mut files = Vec::new();
    for krate in std::fs::read_dir(root.join("crates"))
        .expect("crates")
        .flatten()
    {
        collect(&krate.path().join("src"), &mut files);
    }
    let mut found: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for file in files {
        let keys = key_reads(&std::fs::read_to_string(&file).expect("a source file"));
        if !keys.is_empty() {
            let rel = file
                .strip_prefix(&root)
                .expect("inside the workspace")
                .to_string_lossy()
                .replace('\\', "/");
            found.insert(rel, keys);
        }
    }

    let listed = parse_listed(FIXED);
    for (path, keys) in &found {
        let Some(allowed) = listed.get(path) else {
            panic!("{path} reads {keys:?}: make it a registry action or list it in fixed_keys.txt");
        };
        if let Some(allowed) = allowed {
            let unlisted: Vec<&String> = keys.difference(allowed).collect();
            assert!(
                unlisted.is_empty(),
                "{path} reads {unlisted:?}, not listed as fixed"
            );
        }
    }
    for (path, allowed) in &listed {
        match (found.get(path), allowed) {
            (None, _) => panic!("{path} is listed in fixed_keys.txt but reads no key"),
            (Some(keys), Some(allowed)) => {
                let stale: Vec<&String> = allowed.difference(keys).collect();
                assert!(
                    stale.is_empty(),
                    "{path} is listed with {stale:?}, which it no longer reads"
                );
            }
            (Some(_), None) => {}
        }
    }
}

#[test]
fn the_migrated_drive_camera_and_pause_files_read_no_fixed_key() {
    // The systems that moved to the registry: their reads are actions, not key names.
    for path in [
        "crates/opts-bevy/src/vehicle_sim/input.rs",
        "crates/opts-bevy/src/camera/input.rs",
        "crates/opts-game/src/in_game/pause_toggle.rs",
    ] {
        let text = std::fs::read_to_string(root().join(path)).expect(path);
        assert!(
            key_reads(&text).is_empty(),
            "{path} reads a key by name; ask the registry instead"
        );
        assert!(
            text.contains("action_keys") || text.contains("ActionKeys"),
            "{path}"
        );
    }
}
