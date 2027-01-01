//! Unit tests of `opts-game/src/save/fingerprint.rs`.

use super::*;

#[test]
fn the_hash_is_stable_and_sensitive() {
    assert_eq!(hash_bytes(b""), "cbf29ce484222325");
    assert_eq!(hash_bytes(b"a"), "af63dc4c8601ec8c");
    assert_ne!(hash_bytes(b"ab"), hash_bytes(b"ba"));
}

#[test]
fn a_map_changes_when_a_tile_is_added() {
    let dir = std::env::var_os("HOME")
        .map_or_else(
            || {
                std::env::current_exe()
                    .unwrap()
                    .with_file_name("test-scratch")
            },
            std::path::PathBuf::from,
        )
        .join(".local/share/opts/benchmark/session-save/fingerprint-test");
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(map(&dir), None);
    fs::create_dir_all(&dir).expect("dir");
    assert_eq!(map(&dir), None, "no global.cfg");
    fs::write(dir.join("global.cfg"), "x").expect("cfg");
    let a = map(&dir).expect("hash");
    fs::write(dir.join("tile_0_0.map"), "123").expect("tile");
    let b = map(&dir).expect("hash");
    assert_ne!(a, b);
    assert_eq!(map(&dir), Some(b));
    let _ = fs::remove_dir_all(&dir);
}
