//! Boundary check for repaint discovery (M-0032): the discovery lives in the `opts-repaints`
//! crate, and no source of `opts-game` reaches it through the menu module `new_game_screen`.
//! World loading (`bus_config`, `control_configs`, `control_setvars`) imports the crate directly.

use std::fs;
use std::path::{Path, PathBuf};

/// Every `.rs` file below `dir`, recursively.
fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn no_source_reaches_repaint_discovery_through_the_menu_module() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    rust_files(&root.join("src"), &mut files);
    rust_files(&root.join("tests"), &mut files);
    let this_file = "repaint_boundary_tests.rs";
    let banned = [
        "new_game_screen::repaints",
        "super::repaints",
        "as repaints;",
    ];
    for path in files {
        if path.file_name().is_some_and(|n| n == this_file) {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap_or_default();
        for pattern in banned {
            assert!(
                !text.contains(pattern),
                "{} names `{pattern}`: repaint discovery is imported from opts_repaints",
                path.display()
            );
        }
    }
}
