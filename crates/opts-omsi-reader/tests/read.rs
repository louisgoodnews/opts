//! Reading a resolved file into bytes, and the one error type.

use opts_omsi_reader::{read_file, read_resolved, ReadError};
use std::path::PathBuf;

fn tree(name: &str) -> PathBuf {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("omsi_reader_read_{name}"));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("install");
    std::fs::create_dir_all(root.join("Sceneryobjects/Foo")).unwrap();
    std::fs::write(root.join("Sceneryobjects/Foo/Bar.sco"), b"payload").unwrap();
    std::fs::write(base.join("secret.txt"), b"outside").unwrap();
    root
}

#[test]
fn reads_a_resolved_file_by_any_spelling() {
    let root = tree("ok");
    assert_eq!(
        read_resolved(&root, "sceneryobjects\\foo\\bar.SCO").unwrap(),
        b"payload"
    );
    assert_eq!(
        read_resolved(&root, "Sceneryobjects/Foo/Bar.sco").unwrap(),
        b"payload"
    );
}

#[test]
fn missing_file_is_not_found() {
    let root = tree("missing");
    assert!(matches!(
        read_resolved(&root, "Sceneryobjects/Foo/none.sco"),
        Err(ReadError::NotFound(rel)) if rel == "Sceneryobjects/Foo/none.sco"
    ));
}

#[test]
fn dotdot_outside_the_root_is_an_escape() {
    let root = tree("boundary");
    assert!(matches!(
        read_resolved(&root, "../secret.txt"),
        Err(ReadError::Escape(rel)) if rel == "../secret.txt"
    ));
}

#[test]
fn unreadable_path_is_an_io_error() {
    let root = tree("io");
    // A directory resolves, but reading it as a file fails.
    let err = read_resolved(&root, "Sceneryobjects/Foo").unwrap_err();
    assert!(matches!(err, ReadError::Io { .. }));
    let err = read_file(&root.join("nothing_here.bin")).unwrap_err();
    assert!(matches!(err, ReadError::Io { .. }));
}
