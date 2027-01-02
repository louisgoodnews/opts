//! The folder a vehicle's `[mesh]` paths are relative to.
//!
//! The rule (`docs/src/formats/text/vehicles/model_cfg.md`, counted in
//! `docs/knowledge/reports/05-mesh-base.md`): the config's own folder when it resolves every mesh;
//! otherwise the vehicle's `model` folder when it resolves strictly more; ties go to the config
//! folder. The install root is never a base. The Studio Polygon Lite buses (configs in
//! `Model/Configuration Files/<variant>/`) and the AI variants of the MB C2 BVG need the `model`
//! folder. Used for the player's vehicle, its trailers, AI traffic, parked vehicles and rail
//! units.

use std::path::{Path, PathBuf};

use opts_bevy::OmsiInstall;
use opts_model::model_cfg::ModelConfigRecord;

/// The base folder for the meshes of `model` (read from `cfg_path`) of the vehicle in `bus_dir`,
/// judged by the meshes of every level of detail: the folder of `cfg_path` if it resolves every
/// mesh, else the vehicle's `model` folder if it resolves strictly more, else the folder of
/// `cfg_path`.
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
/// `bus_dir`. The folder of `cfg_path` wins when it resolves every mesh and on a tie; the
/// vehicle's `model` folder wins when it resolves strictly more.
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
