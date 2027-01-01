//! Unit tests of `opts-mesh-dir/src/lib.rs`.

use super::*;

fn tree(name: &str, files: &[&str]) -> PathBuf {
    let dir = std::env::current_exe()
        .unwrap()
        .with_file_name("test-scratch")
        .join(format!("opts_mesh_dir_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for f in files {
        let p = dir.join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, b"x").unwrap();
    }
    dir
}

#[test]
fn meshes_next_to_the_config_keep_the_config_folder() {
    let dir = tree("next", &["Bus/model/model.cfg", "Bus/model/body.o3d"]);
    let install = OmsiInstall::new(&dir);
    let bus = dir.join("Bus");
    let base = mesh_base_dir(&install, &bus, &bus.join("model/model.cfg"), &["body.o3d"]);
    assert_eq!(base, bus.join("model"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_config_in_a_subfolder_takes_its_meshes_from_the_model_folder() {
    let dir = tree(
        "sub",
        &[
            "Bus/Model/Configuration Files/Regional/a.cfg",
            "Bus/Model/Exterior/Body/body.o3d",
            "Bus/Model/Exterior/Body/door.o3d",
        ],
    );
    let install = OmsiInstall::new(&dir);
    let bus = dir.join("Bus");
    let cfg = bus.join("Model/Configuration Files/Regional/a.cfg");
    let base = mesh_base_dir(
        &install,
        &bus,
        &cfg,
        &["Exterior\\Body\\body.o3d", "Exterior\\Body\\door.o3d"],
    );
    // As folders on disk: a case-insensitive file system (Windows) keeps the case as searched.
    assert_eq!(
        std::fs::canonicalize(&base).expect("base exists"),
        std::fs::canonicalize(bus.join("Model")).expect("model folder"),
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_config_folder_that_finds_as_many_stays() {
    let dir = tree(
        "tie",
        &[
            "Bus/model/ai/a.cfg",
            "Bus/model/ai/x.o3d",
            "Bus/model/y.o3d",
        ],
    );
    let install = OmsiInstall::new(&dir);
    let bus = dir.join("Bus");
    let base = mesh_base_dir(
        &install,
        &bus,
        &bus.join("model/ai/a.cfg"),
        &["x.o3d", "y.o3d"],
    );
    assert_eq!(
        base,
        bus.join("model/ai"),
        "one each: the config's folder stays"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
