//! Helpers for the headless installation test: a SHA-256 manifest of a directory tree.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

/// Each file under `root` as `(relative path with forward slashes, SHA-256 hex)`, sorted by path.
pub fn manifest(root: &Path) -> io::Result<Vec<(String, String)>> {
    let mut files = Vec::new();
    collect(root, &mut files)?;
    let mut out = Vec::with_capacity(files.len());
    for file in files {
        let digest = Sha256::digest(fs::read(&file)?);
        let rel = file.strip_prefix(root).unwrap_or(&file);
        let rel = rel.to_string_lossy().replace('\\', "/");
        out.push((rel, format!("{digest:x}")));
    }
    out.sort();
    Ok(out)
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}
