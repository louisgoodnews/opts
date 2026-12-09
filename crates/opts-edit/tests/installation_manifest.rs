//! Headless test of the installation rule (ADR-0059): an import, a move, a save, a reload and an
//! undo never change a byte of the OMSI installation. The installation is a synthetic tree built
//! in a temporary directory under `CARGO_TARGET_TMPDIR`; no OMSI file is copied into the repository.

mod common;

use std::fs;

use opts_edit::{load_tile, save_tile, History, TileDocument};

/// A synthetic OMSI tile with two objects, in the layout the tile parser reads.
const OMSI_TILE: &str = "[version]\n14\n\n\
[object]\n0\nSceneryobjects\\Generic\\car_park.sco\n42\n150.5\n120.25\n5.0\n90\n3\n-2\n1\nlabel\n\n\
[object]\n0\nSceneryobjects\\Generic\\bench.sco\n43\n10.0\n-4.5\n0.0\n180\n0\n0\n0\n\n";

#[test]
fn an_edit_cycle_leaves_the_installation_manifest_unchanged() {
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let install = root.path().join("install");
    let map = install.join("maps").join("Test");
    fs::create_dir_all(&map).unwrap();
    fs::write(map.join("tile_0_0.map"), OMSI_TILE).unwrap();
    fs::write(install.join("OMSI.cfg"), "synthetic\n").unwrap();
    let before = common::manifest(&install).unwrap();
    assert_eq!(before.len(), 2);

    // Import: read the installation's tile and make the native tile from it.
    let bytes = fs::read(map.join("tile_0_0.map")).unwrap();
    let imported = opts_importer::native_tile::native_tile_from_bytes(&bytes).unwrap();
    let mut doc = TileDocument::new(imported.clone()).unwrap();

    // Edit, save into the project (never into the installation), reload, undo, save again.
    let project = root.path().join("project");
    fs::create_dir_all(&project).unwrap();
    let native = project.join("tile_0_0.toml");
    let mut history = History::new();
    history.move_object(&mut doc, 42, [1.0, 2.0, 3.0]).unwrap();
    save_tile(&native, doc.tile()).unwrap();
    assert_eq!(
        load_tile(&native).unwrap().objects[0].position,
        [1.0, 2.0, 3.0]
    );
    assert!(history.undo(&mut doc).unwrap());
    save_tile(&native, doc.tile()).unwrap();
    assert_eq!(load_tile(&native).unwrap(), imported);

    assert_eq!(
        common::manifest(&install).unwrap(),
        before,
        "installation untouched"
    );
}
