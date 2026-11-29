//! OMSI's Windows paths on this file system (`STLoadTex`): backslashes, `..` and letter case, and
//! a `..` that climbs above the install root is refused.

use std::fs;
use std::path::{Path, PathBuf};

use opts_bevy::script_text::resolve_path;

/// An install at `<tmp>/<name>/install` with a texture folder and a file in the install; a file
/// named `Outside.bmp` sits next to the install root, outside it.
fn tree(name: &str) -> (PathBuf, PathBuf) {
    let top = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&top);
    let root = top.join("install");
    fs::create_dir_all(root.join("Vehicles/Bus/texture")).expect("dirs");
    fs::create_dir_all(root.join("Vehicles/Anzeigen/Krueger/230x32")).expect("dirs");
    fs::write(root.join("Vehicles/Anzeigen/Krueger/230x32/Ziel.bmp"), b"x").expect("file");
    fs::write(top.join("Outside.bmp"), b"outside").expect("outside file");
    (root, top)
}

#[test]
fn a_script_path_climbs_out_of_the_texture_folder_and_ignores_letter_case() {
    let (root, _) = tree("script_text_paths_a");
    // The base names `Texture`, the folder on disk is `texture`; the file is `Ziel.bmp`.
    let base = root.join("Vehicles/Bus/Texture");
    let found =
        resolve_path(&root, &base, "..\\..\\anzeigen\\KRUEGER\\230x32\\ziel.BMP").expect("found");
    // Compared as files on disk: a case-insensitive file system (Windows) keeps the letter case
    // as written, a case-sensitive one gets the folder's own.
    assert_eq!(
        fs::canonicalize(&found).expect("found exists"),
        fs::canonicalize(root.join("Vehicles/Anzeigen/Krueger/230x32/Ziel.bmp")).expect("file"),
    );
}

#[test]
fn a_missing_file_is_none() {
    let (root, _) = tree("script_text_paths_b");
    assert!(resolve_path(
        &root,
        &root.join("Vehicles/Bus/texture"),
        "nothing\\here.bmp"
    )
    .is_none());
}

#[test]
fn a_climb_above_the_install_root_is_refused_even_when_the_file_exists_outside() {
    let (root, top) = tree("script_text_paths_c");
    let base = root.join("Vehicles/Bus/Texture");
    // Texture -> Bus -> Vehicles -> install root -> above it: `Outside.bmp` lies next to the root.
    assert!(
        top.join("Outside.bmp").exists(),
        "the outside file is there"
    );
    assert!(resolve_path(&root, &base, "..\\..\\..\\..\\Outside.bmp").is_none());
    assert!(resolve_path(&root, &base, "../../../../outside.BMP").is_none());
    // From the root itself, one `..` is enough to leave it.
    assert!(resolve_path(&root, &root, "..\\Outside.bmp").is_none());
}

#[test]
fn a_climb_that_stays_inside_the_install_root_still_resolves() {
    let (root, _) = tree("script_text_paths_d");
    // Up to the install root, then back down into `Vehicles`: every step stays inside the root.
    let base = root.join("Vehicles/Bus/Texture");
    let found = resolve_path(
        &root,
        &base,
        "..\\..\\..\\Vehicles\\Anzeigen\\Krueger\\230x32\\Ziel.bmp",
    )
    .expect("in-root climb resolves");
    assert_eq!(
        fs::canonicalize(&found).expect("exists"),
        fs::canonicalize(root.join("Vehicles/Anzeigen/Krueger/230x32/Ziel.bmp")).expect("file"),
    );
}
