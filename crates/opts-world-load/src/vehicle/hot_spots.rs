//! Which `[mouseevent]` a vehicle mesh answers (M-0141).
//!
//! A mesh answers its own `[mouseevent]`. A mesh without one that hangs (`[animparent]`) on a
//! hot-spot whose own `[newanim]` is driven by the hot-spot's trigger variable answers that
//! hot-spot too: it is a piece of the moving control itself. The hinged windows of the Valiant
//! Citybus family carry the `[mouseevent]` (`cp_klappfenster_UL1`, animated by
//! `cp_klappfenster_UL1`) on the thin frame (`…VITRES_MOV_MAT_F1C.o3d`) and hang the glass
//! (`…VITRES_MOV_TRANS_F1E/F1I.o3d`) on it: only a frame line a few pixels wide reacted to the
//! mouse, a click on the pane did nothing. ❓ OMSI's own rule is not documented; the condition
//! keeps dashboards that move as a whole (`actia_move`, `vdv_move`, whose displays hang on the
//! dragged base but are driven by other variables) from turning their displays into drag handles.
//! A corpus scan of the installed models finds 2,839 such children in 197 model files: hinged and
//! sliding windows, the Munich Lion's City door flaps, an O550 speedometer needle.

use opts_model::model_cfg::ModelMeshRecord;

/// The trigger a click on `meshes[index]` raises: its own `[mouseevent]`, else the one of the
/// nearest `[animparent]` ancestor with a `[mouseevent]` when that ancestor is animated by the
/// trigger's variable (see the module documentation).
pub(super) fn hot_spot_of(meshes: &[ModelMeshRecord], index: usize) -> Option<&str> {
    let mesh = meshes.get(index)?;
    if let Some(own) = event(mesh) {
        return Some(own);
    }
    let same = |a: &str, b: &str| a.trim().eq_ignore_ascii_case(b.trim());
    let mut at = mesh.animparent.as_deref()?;
    // At most one step per mesh: a loop of parents ends the walk.
    for _ in 0..meshes.len() {
        let parent = meshes
            .iter()
            .find(|m| m.mesh_ident.as_deref().is_some_and(|i| same(i, at)))?;
        if let Some(trigger) = event(parent) {
            let moves_with_it = parent
                .anims
                .iter()
                .filter_map(|a| a.driver_variable())
                .any(|v| same(v, trigger));
            return moves_with_it.then_some(trigger);
        }
        at = parent.animparent.as_deref()?;
    }
    None
}

/// A mesh's own `[mouseevent]`, trimmed; `None` when it has none or it is blank.
fn event(mesh: &ModelMeshRecord) -> Option<&str> {
    mesh.mouseevent
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
}

#[cfg(test)]
#[path = "hot_spots/tests/unit.rs"]
mod tests;
