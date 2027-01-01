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
#[path = "validate/tests/unit.rs"]
mod tests;
