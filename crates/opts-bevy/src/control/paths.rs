//! Filesystem policy of the control server: reads below the OMSI root or an allowed directory,
//! writes below the reports directory or an allowed directory. Paths are canonicalised first, so
//! `..` segments and symlinks cannot escape.

use std::path::{Path, PathBuf};

use bevy::prelude::Resource;
use opts_cli::protocol::{code, RpcError};

/// Allowed roots.
#[derive(Resource, Debug, Clone, Default)]
pub struct PathPolicy {
    /// Directories commands may read from.
    pub read_roots: Vec<PathBuf>,
    /// Directories commands may write to.
    pub write_roots: Vec<PathBuf>,
}

fn forbidden(path: &Path, what: &str) -> RpcError {
    RpcError::new(
        code::FORBIDDEN_PATH,
        format!("{what} outside the allowed directories: {}", path.display()),
    )
}

fn within(path: &Path, roots: &[PathBuf]) -> bool {
    roots
        .iter()
        .filter_map(|r| r.canonicalize().ok())
        .any(|r| path.starts_with(r))
}

impl PathPolicy {
    /// Resolves a path for reading.
    ///
    /// # Errors
    /// `1004` when it does not exist, `1002` when it is outside the read roots.
    pub fn check_read(&self, path: &Path) -> Result<PathBuf, RpcError> {
        let real = path.canonicalize().map_err(|_| {
            RpcError::new(
                code::NOT_FOUND,
                format!("{} does not exist", path.display()),
            )
        })?;
        if within(&real, &self.read_roots) || within(&real, &self.write_roots) {
            Ok(real)
        } else {
            Err(forbidden(path, "read"))
        }
    }

    /// Resolves a path for writing (the file itself may not exist yet; its directory must).
    ///
    /// # Errors
    /// `1004` when the directory does not exist, `1002` when it is outside the write roots or
    /// when the target already exists as a symbolic link.
    pub fn check_write(&self, path: &Path) -> Result<PathBuf, RpcError> {
        let name = path
            .file_name()
            .ok_or_else(|| RpcError::invalid_params("path has no file name"))?;
        let dir = match path.parent() {
            Some(p) if !p.as_os_str().is_empty() => p,
            _ => Path::new("."),
        };
        let real_dir = dir.canonicalize().map_err(|_| {
            RpcError::new(code::NOT_FOUND, format!("{} does not exist", dir.display()))
        })?;
        if !within(&real_dir, &self.write_roots) {
            tracing::warn!(target: "opts_bevy::control", path = %path.display(), "write refused: outside the write roots");
            return Err(forbidden(path, "write"));
        }
        let target = real_dir.join(name);
        refuse_symlink(path, &target)?;
        tracing::debug!(target: "opts_bevy::control", path = %target.display(), "write allowed");
        Ok(target)
    }
}

/// Refuses a write target that is itself a symbolic link: writing would follow it out of the roots.
/// `symlink_metadata` inspects the link itself, not what it points to.
fn refuse_symlink(path: &Path, target: &Path) -> Result<(), RpcError> {
    let is_link = std::fs::symlink_metadata(target).is_ok_and(|m| m.file_type().is_symlink());
    if is_link {
        tracing::warn!(target: "opts_bevy::control", path = %path.display(), "write refused: target is a symbolic link");
        return Err(RpcError::new(
            code::FORBIDDEN_PATH,
            format!("write refused: {} is a symbolic link", path.display()),
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "paths/tests/unit.rs"]
mod tests;
