//! Coordinate conversion bridge converting parsed OMSI 3D geometry into Bevy [`Mesh`] assets.
//!
//! OMSI `.o3d` and DirectX `.x` mesh formats use a **left-handed, Y-up** coordinate system
//! with counter-clockwise front-face winding. Bevy uses a **right-handed, Y-up** coordinate
//! system.
//!
//! Per [`coordinates.md`](../../../../docs/src/architecture/coordinates.md):
//! - $X_{\text{bevy}} = X_{\text{omsi}}$
//! - $Y_{\text{bevy}} = Y_{\text{omsi}}$
//! - $Z_{\text{bevy}} = -Z_{\text{omsi}}$
//! - Normal $Z$ components are negated ($N_z \to -N_z$)
//! - Triangle face indices $[i_0, i_1, i_2]$ are reversed to $[i_0, i_2, i_1]$ to preserve
//!   front-face counter-clockwise rasterization after the single-axis reflection.
//!
//! The conversions run on the `opts-model` records (M-0177 S9a and S9b). The one parser-typed
//! entry left is [`o3d_to_bevy_meshes_by_material`], kept for `examples/mesh_convert_probe`, which
//! tests the parser's own model.

use bevy::asset::RenderAssetUsages;
use bevy::math::Vec3;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use opts_core::formats::o3d::O3d;
use opts_importer::mesh_o3d::mesh_from_parsed_o3d;

mod o3d_record;
pub use o3d_record::o3d_record_to_bevy_mesh;

mod skin;
#[cfg(test)]
pub(crate) use skin::first_positive_entries;
pub use skin::skin_table_record_slots;

/// Whether the `0x79` matrix chunk is applied to vertices (see the comment in
/// [`o3d_to_bevy_meshes_by_material`]); off because vertices are already baked.
pub const APPLY_O3D_MATRIX: bool = false;

/// Converts a parsed [`O3d`] into one Bevy [`Mesh`] per material slot actually referenced by a
/// face. A boundary shim for `examples/mesh_convert_probe`, which tests the parser's own model;
/// the loaders use [`o3d_to_bevy_meshes_by_material_slots`] on the record.
#[must_use]
pub fn o3d_to_bevy_meshes_by_material(o3d: &O3d) -> Vec<(usize, Mesh)> {
    o3d_to_bevy_meshes_by_material_slots(&mesh_from_parsed_o3d(o3d), None)
}

mod by_material;
pub use by_material::o3d_to_bevy_meshes_by_material_slots;

mod xfile;
pub use xfile::{
    parse_mesh_file, parse_mesh_records, smooth_normal_mesh, x_mesh_record_to_bevy_meshes,
    x_mesh_record_to_combined_bevy_mesh, x_submesh_record_to_bevy_mesh,
};

mod tree;
pub use tree::{tree_billboard_material, tree_billboard_mesh};

mod trailer_joint;
pub use trailer_joint::{
    dominant_joint, model_dir_from_omsi, raw_dir_from_omsi, remap_trailer_end, trailer_end_axis,
    trailer_end_vertices, SkinEntry, TRAILER_BAND_M,
};
mod trailer_joint_mesh;
pub use trailer_joint_mesh::remap_bellow_trailer_end;

#[cfg(test)]
mod finite_tests;
#[cfg(test)]
mod skin_tests;
#[cfg(test)]
#[path = "mesh/tests/unit.rs"]
mod tests;
#[cfg(test)]
mod trailer_joint_tests;
#[cfg(test)]
mod x_palette_tests;
