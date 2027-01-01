//! Unit tests of `opts-bevy/src/hot_reload/validate.rs`.

use super::*;

fn temp(name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let dir = std::env::current_exe()
        .unwrap()
        .with_file_name("test-scratch")
        .join(format!("opts_validate_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let p = dir.join(name);
    std::fs::write(&p, bytes).expect("write");
    p
}

#[test]
fn empty_and_missing_files_fail() {
    let empty = temp("e.sco", b"");
    assert!(validate(&empty, ReloadKind::Sco)
        .unwrap_err()
        .contains("empty"));
    assert!(
        validate(Path::new("/definitely/missing.sco"), ReloadKind::Sco)
            .unwrap_err()
            .contains("cannot read")
    );
}

#[test]
fn garbage_meshes_and_textures_fail() {
    let mesh = temp("g.o3d", b"not a mesh at all");
    assert!(validate(&mesh, ReloadKind::Mesh).is_err());
    let tex = temp("g.png", b"not an image");
    assert!(validate(&tex, ReloadKind::Texture).is_err());
}

#[test]
fn plain_text_configs_pass() {
    let sco = temp("ok.sco", b"[friendlyname]\nA test object\n");
    assert!(validate(&sco, ReloadKind::Sco).is_ok());
    let cfg = temp("notes.cfg", b"anything");
    assert!(validate(&cfg, ReloadKind::Config).is_ok());
}
