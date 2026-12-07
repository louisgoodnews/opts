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
//! The conversions run on the `opts-model` records (M-0177 S9a); the functions that take a
//! parsed [`O3d`] copy it into the record first and remain for the callers not yet moved.

use bevy::asset::RenderAssetUsages;
use bevy::math::Vec3;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use opts_core::formats::o3d::O3d;

mod o3d_record;
pub use o3d_record::{o3d_record_to_bevy_mesh, o3d_to_bevy_mesh};

mod skin;
#[cfg(test)]
pub(crate) use skin::first_positive_entries;
pub use skin::{skin_table, skin_table_record_slots, skin_table_slots};

/// Whether the `0x79` matrix chunk is applied to vertices (see the comment in
/// [`o3d_to_bevy_meshes_by_material`]); off because vertices are already baked.
pub const APPLY_O3D_MATRIX: bool = false;

/// Converts an [`O3d`] into one Bevy [`Mesh`] per material slot actually referenced by a face.
///
/// Returns `(material_index, mesh)` pairs. Vertices are remapped per submesh and use the same
/// handedness conversion as [`o3d_to_bevy_mesh`].
#[must_use]
pub fn o3d_to_bevy_meshes_by_material(o3d: &O3d) -> Vec<(usize, Mesh)> {
    o3d_to_bevy_meshes_by_material_slots(o3d, None)
}

mod by_material;
pub use by_material::o3d_to_bevy_meshes_by_material_slots;

mod xfile;
pub use xfile::{
    parse_mesh_file, parse_mesh_records, smooth_normal_mesh, x_mesh_record_to_bevy_meshes,
    x_mesh_record_to_combined_bevy_mesh, x_mesh_to_bevy_meshes, x_mesh_to_combined_bevy_mesh,
    x_submesh_record_to_bevy_mesh, x_submesh_to_bevy_mesh,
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
mod skin_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod trailer_joint_tests;
