//! Scanning the sources for `KeyCode::` reads and parsing the fixed-key list (see `main.rs`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub(super) type Listed = BTreeMap<String, Option<BTreeSet<String>>>;

/// Test files and test folders are not production code.
pub(super) fn is_test_name(name: &str) -> bool {
    name == "tests" || name == "examples" || name == "tests.rs" || name.ends_with("_tests.rs")
}

/// Every `.rs` file below `dir` that is production code.
pub(super) fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if is_test_name(&name) {
            continue;
        }
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The `KeyCode::` names of the production code of one file. Comment lines and the test module
/// (a `#[cfg(test)]` item, a block or a single `mod x;` line) are skipped.
pub(super) fn key_reads(text: &str) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    let mut pending_test_item = false;
    let mut in_test_block = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if in_test_block {
            in_test_block = !line.starts_with('}');
            continue;
        }
        if trimmed.starts_with("#[cfg(test)]") {
            pending_test_item = true;
            continue;
        }
        if pending_test_item {
            pending_test_item = false;
            in_test_block = line.trim_end().ends_with('{');
            continue;
        }
        if trimmed.starts_with("//") {
            continue;
        }
        for part in line.split("KeyCode::").skip(1) {
            let name: String = part
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect();
            if !name.is_empty() {
                keys.insert(name);
            }
        }
    }
    keys
}

/// Parses `fixed_keys.txt`: `path | keys | reason` per line, `#` lines are comments.
pub(super) fn parse_listed(text: &str) -> Listed {
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|line| {
            let parts: Vec<&str> = line.split(" | ").collect();
            assert_eq!(
                parts.len(),
                3,
                "fixed_keys.txt: expected three fields: {line}"
            );
            assert!(
                !parts[2].trim().is_empty(),
                "fixed_keys.txt: no reason: {line}"
            );
            let keys = if parts[1].trim() == "*" {
                None
            } else {
                Some(parts[1].split(',').map(|k| k.trim().to_owned()).collect())
            };
            (parts[0].trim().to_owned(), keys)
        })
        .collect()
}
