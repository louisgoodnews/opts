//! The folder a vehicle's `[mesh]` paths are relative to.
//!
//! The specification (`docs/src/formats/text/vehicles/model_cfg.md`) says the vehicle's `model\`
//! folder. Almost every vehicle keeps its `model.cfg` in that folder,
//! so the config's own folder has served so far; the Studio Polygon Lite buses keep theirs in
//! `Model/Configuration Files/<variant>/` and name the meshes from `Model/` (526 of 527 parts were
//! not found), as do the AI variants of the MB C2 BVG (none found). The config's folder stays the
//! default; the vehicle's `model` folder is taken when it resolves more of the meshes. Used for the
//! player's vehicle, its trailers, AI traffic, parked vehicles and rail units.

use std::path::{Path, PathBuf};

use opts_bevy::OmsiInstall;
use opts_model::model_cfg::ModelConfigRecord;

/// The base folder for the meshes of `model` (read from `cfg_path`) of the vehicle in `bus_dir`,
/// judged by the meshes of every level of detail.
pub fn model_mesh_dir(
    install: &OmsiInstall,
    bus_dir: &Path,
    cfg_path: &Path,
    model: &ModelConfigRecord,
) -> PathBuf {
    let meshes: Vec<&str> = model
        .lods
        .iter()
        .flat_map(|l| l.meshes.iter().map(|m| m.path.as_str()))
        .collect();
    mesh_base_dir(install, bus_dir, cfg_path, &meshes)
}

/// The base folder for `meshes` (paths from the `model.cfg` at `cfg_path`) of the vehicle in
/// `bus_dir`.
pub(crate) fn mesh_base_dir(
    install: &OmsiInstall,
    bus_dir: &Path,
    cfg_path: &Path,
    meshes: &[&str],
) -> PathBuf {
    let cfg_dir = cfg_path.parent().map(Path::to_path_buf).unwrap_or_default();
    let Some(model_dir) = install.find_in(bus_dir, "model") else {
        return cfg_dir;
    };
    if model_dir == cfg_dir {
        return cfg_dir;
    }
    let found = |base: &Path| {
        meshes
            .iter()
            .filter(|m| install.find_in(base, m).is_some())
            .count()
    };
    let in_cfg = found(&cfg_dir);
    if in_cfg == meshes.len() {
        return cfg_dir;
    }
    if found(&model_dir) > in_cfg {
        tracing::info!(cfg = %cfg_dir.display(), model = %model_dir.display(), "vehicle meshes are relative to the vehicle's model folder");
        model_dir
    } else {
        cfg_dir
    }
}

#[cfg(test)]
#[path = "tests/unit.rs"]
mod tests;
