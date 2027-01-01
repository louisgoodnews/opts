//! Unit tests of `opts-cli/src/token.rs`.

use super::*;

#[test]
fn the_file_is_the_source_when_the_environment_is_empty() {
    assert_eq!(combine(Some("abc".into()), None), Ok(Some("abc".into())));
}

#[test]
fn the_environment_is_the_source_without_a_file() {
    let env = Some(OsString::from("xyz"));
    assert_eq!(combine(None, env), Ok(Some("xyz".into())));
    assert_eq!(combine(None, None), Ok(None));
}

#[test]
fn both_sources_at_once_are_refused() {
    let err = combine(Some("a".into()), Some(OsString::from("b"))).unwrap_err();
    assert!(err.contains("not both"), "{err}");
}

/// A token file with `mode`, in a folder next to the test binary (never `/tmp`).
#[cfg(unix)]
fn token_file(name: &str, mode: u32) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let exe = std::env::current_exe().expect("test binary path");
    let dir = exe
        .parent()
        .expect("folder of the binary")
        .join("token-files");
    std::fs::create_dir_all(&dir).expect("folder");
    let path = dir.join(format!("{name}-{}", std::process::id()));
    std::fs::write(&path, "0123456789abcdef0123456789abcdef\n").expect("write");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).expect("mode");
    path
}

#[cfg(unix)]
#[test]
fn a_0600_token_file_is_accepted() {
    let path = token_file("accept-0600", 0o600);
    let got = read_token_file(&path);
    let _ = std::fs::remove_file(&path);
    assert_eq!(got, Ok("0123456789abcdef0123456789abcdef".into()));
}

#[cfg(unix)]
#[test]
fn a_0644_token_file_is_refused() {
    let path = token_file("refuse-0644", 0o644);
    let got = read_token_file(&path);
    let _ = std::fs::remove_file(&path);
    let err = got.unwrap_err();
    assert!(
        err.contains("group or others") && err.contains("0600"),
        "{err}"
    );
}
