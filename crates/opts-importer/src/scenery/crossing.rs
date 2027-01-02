//! The parser's crossing algorithms on records (M-0177 S9c): the ground faces of a crossing's
//! bent meshes, and a scenery object bent over its base. Each function copies the records into
//! the parser's model, runs the parser's own algorithm and returns plain values (R1, R3).

use opts_model::{BaseSurfaceRecord, O3dRecord, SceneryRecord};
use opts_omsi::formats::o3d::O3d;
use opts_omsi::formats::scenery::{crossing_ground_faces, SceneryObject};

use super::path::{helper_from_sco, parsed_helper, parsed_path, path_from_sco};
use super::scenery_from_object;
use super::surface::parsed_base_surface;
use crate::mesh_o3d::parsed_from_record;

#[cfg(test)]
mod bent_tests;
#[cfg(test)]
#[path = "crossing/tests/unit.rs"]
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

/// The scenery object bent over `base`, as the parser's `SceneryObject::bent` bends it: its
/// `[path]`s and `[splinehelper]` arms are copied into the parser's model, bent there and copied
/// back; the rest of the record is unchanged.
#[must_use]
pub fn bent_scenery(sco: &SceneryRecord, base: &BaseSurfaceRecord) -> SceneryRecord {
    let parsed = SceneryObject {
        paths: sco.paths.iter().map(parsed_path).collect(),
        spline_helpers: sco.spline_helpers.iter().map(parsed_helper).collect(),
        ..SceneryObject::default()
    };
    let bent = parsed.bent(&parsed_base_surface(base));
    SceneryRecord {
        paths: bent.paths.iter().map(path_from_sco).collect(),
        spline_helpers: bent.spline_helpers.iter().map(helper_from_sco).collect(),
        ..sco.clone()
    }
}

/// The parser's scenery object bent over `base`, for the callers that still hold the parser type
/// (the world-load scenery cache): the bend runs on the record copy ([`bent_scenery`]), and its
/// paths and arms are copied back into the parser's values field by field.
#[must_use]
pub fn bent_parsed_scenery(sco: &SceneryObject, base: &BaseSurfaceRecord) -> SceneryObject {
    let bent = bent_scenery(&scenery_from_object(sco), base);
    SceneryObject {
        paths: bent.paths.iter().map(parsed_path).collect(),
        spline_helpers: bent.spline_helpers.iter().map(parsed_helper).collect(),
        ..sco.clone()
    }
}
