//! The installation lookup rejects a `..` that climbs above the install root (never clamped), and
//! resolves one that stays inside it, from any base directory below the root.

use opts_bevy::install::OmsiInstall;
use std::path::PathBuf;

/// `<name>/install/Sceneryobjects/Foo/Bar.sco` and `<name>/secret.txt` outside the install root.
fn tree(name: &str) -> PathBuf {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("install_escape_{name}"));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("install");
    std::fs::create_dir_all(root.join("Sceneryobjects/Foo")).unwrap();
    std::fs::write(root.join("Sceneryobjects/Foo/Bar.sco"), b"payload").unwrap();
    std::fs::write(base.join("secret.txt"), b"outside").unwrap();
    root
}

#[test]
fn find_file_rejects_an_escape_instead_of_clamping_it() {
    let root = tree("file");
    let install = OmsiInstall::new(&root);
    assert!(install.find_file("Sceneryobjects/Foo/Bar.sco").is_some());
    // Clamping would name `install/Sceneryobjects/Foo/Bar.sco`, which exists.
    assert!(install
        .find_file("../install/Sceneryobjects/Foo/Bar.sco")
        .is_none());
    assert!(install.find_file("..\\secret.txt").is_none());
}

#[test]
fn find_in_rejects_a_climb_above_the_root_from_a_base_below_it() {
    let root = tree("in");
    let install = OmsiInstall::new(&root);
    let base = root.join("Sceneryobjects/Foo");
    // Three levels up from `Foo` is above the install root: rejected.
    assert!(install.find_in(&base, "../../../secret.txt").is_none());
    assert!(install
        .find_in(&base, "../../../install/Sceneryobjects/Foo/Bar.sco")
        .is_none());
    // A climb that stays inside the root resolves, even though it leaves the base folder.
    assert!(install.find_in(&base, "../Foo/Bar.sco").is_some());
}
