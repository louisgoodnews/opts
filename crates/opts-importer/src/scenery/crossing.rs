//! The parser's crossing algorithms on records (M-0177 S9c): the ground faces of a crossing's
//! bent meshes, and a scenery object bent over its base. Each function copies the records into
//! the parser's model, runs the parser's own algorithm and returns plain values (R1, R3).

use opts_model::{BaseSurfaceRecord, O3dRecord};
use opts_omsi::formats::o3d::O3d;
use opts_omsi::formats::scenery::{crossing_ground_faces, SceneryObject};

use super::surface::parsed_base_surface;
use crate::mesh_o3d::parsed_from_record;

#[cfg(test)]
mod tests;

/// The ground faces of a crossing's meshes (mesh axes), as the parser's `crossing_ground_faces`
/// finds them over `base` (no base: the faces against height 0).
#[must_use]
pub fn crossing_ground_faces_of(
    meshes: &[O3dRecord],
    base: Option<&BaseSurfaceRecord>,
) -> Vec<[[f32; 3]; 3]> {
    let parsed: Vec<O3d> = meshes.iter().map(parsed_from_record).collect();
    let base = base.map(parsed_base_surface);
    crossing_ground_faces(&parsed, base.as_ref())
        .into_iter()
        .map(|f| f.map(|v| v.to_array()))
        .collect()
}

/// The scenery object bent over `base`, as the parser's `SceneryObject::bent` bends it. The
/// object is the parser's model: its `[path]`s and `[splinehelper]`s are not on the record.
#[must_use]
pub fn bent_scenery(sco: &SceneryObject, base: &BaseSurfaceRecord) -> SceneryObject {
    sco.bent(&parsed_base_surface(base))
}
