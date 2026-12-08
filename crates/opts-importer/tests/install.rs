//! The importer's install lookup is the reader's: it matches names ignoring case and rejects an escape.
use opts_importer::install::{find_file, list_dir};
use std::path::PathBuf;

fn tree(name: &str) -> PathBuf {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("importer_install_{name}"));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("install");
    std::fs::create_dir_all(root.join("Sceneryobjects/Foo")).unwrap();
    std::fs::write(root.join("Sceneryobjects/Foo/Bar.sco"), b"payload").unwrap();
    std::fs::write(base.join("secret.txt"), b"outside").unwrap();
    root
}

#[test]
fn find_file_matches_names_ignoring_case_and_separator() {
    let root = tree("case");
    let found = find_file(&root, "sceneryobjects\\FOO/bar.SCO").expect("found");
    // A case-insensitive file system (Windows, macOS) answers to the spelling asked for, so the
    // stored spelling is only guaranteed elsewhere. The file reached must be the same everywhere.
    assert_eq!(std::fs::read(&found).unwrap(), b"payload");
    if cfg!(target_os = "linux") {
        assert!(found.ends_with("Sceneryobjects/Foo/Bar.sco"));
    }
}

#[test]
fn find_file_rejects_an_escape_above_the_root() {
    let root = tree("escape");
    assert!(find_file(&root, "..\\secret.txt").is_none());
    assert!(find_file(&root, "../install/Sceneryobjects/Foo/Bar.sco").is_none());
}

#[test]
fn list_dir_indexes_entries_by_lower_case_name() {
    let root = tree("list");
    let listing = list_dir(&root.join("Sceneryobjects")).expect("listing");
    assert!(listing.contains_key("foo"));
}
