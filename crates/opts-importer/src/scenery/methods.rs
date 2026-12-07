//! The parser's `SceneryObject` methods on records (M-0177 S9e3). The rule of each method is the
//! parser's: the record is copied into a parser object that holds only the fields the rule reads,
//! and the parser's own method runs on the copy (R3). No rule is re-derived here.

use opts_model::SceneryRecord;
use opts_omsi::formats::scenery::{SceneryObject, ScoMesh};

use super::path::parsed_path;

/// A parser object with the fields the editor and depot rules read: the `[onlyeditor]` flags,
/// `[depot]`, the `[groups]`, the `[path]`s and one (empty) mesh per record mesh.
fn rule_copy(sco: &SceneryRecord) -> SceneryObject {
    SceneryObject {
        only_editor: sco.only_editor,
        depot: sco.depot,
        groups: sco.groups.clone(),
        paths: sco.paths.iter().map(parsed_path).collect(),
        meshes: sco
            .meshes
            .iter()
            .map(|m| ScoMesh {
                only_editor: m.only_editor,
                ..ScoMesh::new(m.file.clone())
            })
            .collect(),
        ..SceneryObject::default()
    }
}

/// Whether a placed object of this `.sco` is a depot place (the parser's `is_depot_place`).
#[must_use]
pub fn is_depot_place(sco: &SceneryRecord, sco_file: &str) -> bool {
    rule_copy(sco).is_depot_place(sco_file)
}

/// Whether mesh `i` is drawn in the game (the parser's `mesh_in_game`).
#[must_use]
pub fn mesh_in_game(sco: &SceneryRecord, i: usize) -> bool {
    rule_copy(sco).mesh_in_game(i)
}

/// Whether the object has meshes and none of them is drawn in the game (the parser's
/// `is_editor_only`).
#[must_use]
pub fn is_editor_only(sco: &SceneryRecord) -> bool {
    rule_copy(sco).is_editor_only()
}
