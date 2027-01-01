//! Unit tests of `opts-world-load/src/vehicle/hot_spots.rs`.

use super::*;
use opts_importer::bus::model_cfg::model_config_from_bytes;

fn meshes(text: &str) -> Vec<ModelMeshRecord> {
    let config = model_config_from_bytes(text.as_bytes()).expect("model");
    config.lods.into_iter().next().expect("lod").meshes
}

/// The Valiant's hinged window: the frame carries the hot-spot and turns with its variable,
/// the glass hangs on it; a second glass hangs on the first.
const WINDOW: &str = "[mesh]\nframe.o3d\n[mesh_ident]\nf1\n[mouseevent]\ncp_klappfenster_UL1\n\
[newanim]\norigin_from_mesh\nanim_rot\ncp_klappfenster_UL1\n30\n\n\
[mesh]\nglass_ext.o3d\n[mesh_ident]\nf1e\n[animparent]\nF1\n\n\
[mesh]\nglass_int.o3d\n[animparent]\nf1e\n\n\
[mesh]\nhandle.o3d\n[animparent]\nf1\n[mouseevent]\nhandle_click\n";

#[test]
fn the_glass_of_a_hinged_window_answers_its_frame() {
    let m = meshes(WINDOW);
    assert_eq!(hot_spot_of(&m, 0), Some("cp_klappfenster_UL1"), "the frame");
    assert_eq!(hot_spot_of(&m, 1), Some("cp_klappfenster_UL1"), "the glass");
    assert_eq!(
        hot_spot_of(&m, 2),
        Some("cp_klappfenster_UL1"),
        "glass on glass"
    );
    assert_eq!(
        hot_spot_of(&m, 3),
        Some("handle_click"),
        "an own event wins"
    );
    assert_eq!(hot_spot_of(&m, 4), None, "out of range");
}

/// A dashboard dragged as a whole: its displays hang on the base, but the base turns with a
/// variable of its own, so the displays stay plain meshes.
const DASHBOARD: &str = "[mesh]\nbase.o3d\n[mesh_ident]\ncp_basis\n[mouseevent]\nvdv_move\n\
[newanim]\nanim_trans\nvdv_move_x\n1\n\n\
[mesh]\ndisplay.o3d\n[animparent]\ncp_basis\n\n\
[mesh]\nstatic.o3d\n[mesh_ident]\nloop_a\n[animparent]\nloop_b\n\n\
[mesh]\nother.o3d\n[mesh_ident]\nloop_b\n[animparent]\nloop_a\n";

#[test]
fn a_display_on_a_dragged_dashboard_stays_unclickable() {
    let m = meshes(DASHBOARD);
    assert_eq!(hot_spot_of(&m, 0), Some("vdv_move"));
    assert_eq!(hot_spot_of(&m, 1), None);
    assert_eq!(hot_spot_of(&m, 2), None, "a loop of parents ends the walk");
}
