//! Finds the `.hum` profiles of an installation by walking its `Humans` folder, for the case
//! where the catalogue cannot be used (it failed to open, or was never built).

use std::path::{Path, PathBuf};

/// Every `.hum` file below the install's `Humans` folder, as paths relative to `root`
/// (`Humans/Other/man01.hum`), sorted case-insensitively like the catalogue's listing.
pub(super) fn installed_human_profiles(root: &Path) -> Vec<String> {
    let Some(humans) = child_dir_ci(root, "Humans") else {
        return Vec::new();
    };
    let mut found = Vec::new();
    collect_hum(root, &humans, &mut found);
    found.sort_by_key(|p| p.to_lowercase());
    found
}

/// The folder called `name` (any case) directly inside `parent`.
fn child_dir_ci(parent: &Path, name: &str) -> Option<PathBuf> {
    std::fs::read_dir(parent)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.is_dir() && p.file_name().is_some_and(|n| n.eq_ignore_ascii_case(name)))
}

/// Adds every `.hum` below `dir`, recursively, as a path relative to `root`.
fn collect_hum(root: &Path, dir: &Path, found: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for path in entries.flatten().map(|e| e.path()) {
        if path.is_dir() {
            collect_hum(root, &path, found);
        } else if path
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("hum"))
        {
            if let Ok(rel) = path.strip_prefix(root) {
                found.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
}
