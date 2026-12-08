//! Install-relative lookup: case, separators, missing files and the install-root boundary.
//!
//! Every test builds its own tree under the target directory (`CARGO_TARGET_TMPDIR`); no OMSI
//! content is read.

use opts_omsi_reader::{components, find_file, normalize};
use std::path::{Path, PathBuf};

/// A fresh tree: `<name>/install/Sceneryobjects/Foo/Bar.sco` and a file `<name>/secret.txt`
/// outside the install root. Returns the install root.
fn tree(name: &str) -> PathBuf {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("omsi_reader_{name}"));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("install");
    std::fs::create_dir_all(root.join("Sceneryobjects/Foo")).unwrap();
    std::fs::write(root.join("Sceneryobjects/Foo/Bar.sco"), b"payload").unwrap();
    std::fs::write(base.join("secret.txt"), b"outside").unwrap();
    root
}

#[test]
fn lookup_ignores_case() {
    let root = tree("case");
    let found = find_file(&root, "sceneryobjects/foo/bar.SCO").expect("case-insensitive hit");
    // A case-insensitive file system (Windows, macOS) answers to the spelling asked for, so the
    // stored spelling is only guaranteed elsewhere. The file reached must be the same everywhere.
    assert_eq!(std::fs::read(&found).unwrap(), b"payload");
    if cfg!(target_os = "linux") {
        assert!(found.ends_with("Sceneryobjects/Foo/Bar.sco"));
    }
}

#[test]
fn backslash_and_slash_are_equivalent() {
    let root = tree("separators");
    let slash = find_file(&root, "Sceneryobjects/Foo/Bar.sco");
    let back = find_file(&root, "Sceneryobjects\\Foo\\Bar.sco");
    let mixed = find_file(&root, "Sceneryobjects\\Foo/Bar.sco");
    assert!(slash.is_some());
    assert_eq!(slash, back);
    assert_eq!(slash, mixed);
    assert_eq!(normalize("A\\b/C"), "A/b/C");
}

#[test]
fn missing_file_is_none() {
    let root = tree("missing");
    assert!(find_file(&root, "Sceneryobjects/Foo/missing.sco").is_none());
    assert!(find_file(&root, "NoSuchFolder/Bar.sco").is_none());
}

#[test]
fn dotdot_cannot_leave_the_root() {
    let root = tree("boundary");
    assert!(find_file(&root, "../secret.txt").is_none());
    assert!(find_file(&root, "..\\secret.txt").is_none());
    assert!(find_file(&root, "Sceneryobjects/../../secret.txt").is_none());
    // Climbs above the root: rejected, not clamped to `install/Sceneryobjects/...`.
    assert!(find_file(&root, "../install/Sceneryobjects/Foo/Bar.sco").is_none());
    assert!(find_file(&root, "Sceneryobjects/Foo/../Foo/Bar.sco").is_some());
}

#[test]
fn components_resolve_dotdot_and_dots() {
    assert_eq!(
        components(" ./a//./B "),
        vec!["a".to_string(), "B".to_string()]
    );
    // A `..` with nothing left to remove is kept: it marks an escape, it is not dropped.
    assert_eq!(
        components("..\\.."),
        vec!["..".to_string(), "..".to_string()]
    );
    assert_eq!(
        components("a\\..\\..\\b"),
        vec!["..".to_string(), "b".to_string()]
    );
}

#[test]
fn result_stays_below_the_root_as_spelled() {
    let root = tree("spelling");
    let via_dotdot: &Path = &root.join("..").join("install");
    let found = find_file(via_dotdot, "Sceneryobjects/Foo/Bar.sco").expect("hit");
    assert!(found.starts_with(via_dotdot));
    assert!(found.ends_with("Sceneryobjects/Foo/Bar.sco"));
}
