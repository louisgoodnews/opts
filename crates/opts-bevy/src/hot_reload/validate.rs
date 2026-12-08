//! Parses a changed file completely before anything is replaced ("validate, then apply").
//! The parse checks are importer functions (`opts_importer::check`); this file picks the kind.

use std::path::Path;

use opts_importer::check::{check_bytes, CheckKind};

use super::events::ReloadKind;

/// Whether `path` holds a usable file of `kind`.
///
/// # Errors
/// A readable description: unreadable, empty (typical for a half-written save) or the parser's message.
pub fn validate(path: &Path, kind: ReloadKind) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if bytes.is_empty() {
        return Err("the file is empty".into());
    }
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let check = |kind: CheckKind| check_bytes(kind, &bytes).map_err(|e| e.0);
    match kind {
        ReloadKind::Mesh => crate::mesh::parse_mesh_records(path, &bytes).map(|_| ()),
        ReloadKind::Texture => crate::texture::load_bevy_image(&bytes)
            .map(|_| ())
            .map_err(|e| e.to_string()),
        ReloadKind::Tile => check(CheckKind::Tile),
        ReloadKind::Terrain => check(CheckKind::Terrain),
        ReloadKind::Sco => check(CheckKind::Sco),
        ReloadKind::Sli => check(CheckKind::Sli),
        ReloadKind::Bus => check(CheckKind::Bus),
        ReloadKind::Human => check(CheckKind::Human),
        ReloadKind::Config if name.starts_with("model") => check(CheckKind::ModelConfig),
        ReloadKind::Config if name == "global.cfg" => check(CheckKind::MapManifest),
        ReloadKind::Config | ReloadKind::Audio => Ok(()),
    }
}

#[cfg(test)]
mod tests {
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
}
