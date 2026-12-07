//! Integration test binary for the mesh loader: O3D colours and conversion, the plugin and X meshes.
use bevy::app::App;
use bevy::asset::AssetPlugin;
use bevy::mesh::{Indices, Mesh, VertexAttributeValues};
use bevy::MinimalPlugins;

use opts_bevy::mesh::{
    o3d_record_to_bevy_mesh, x_mesh_record_to_bevy_meshes, x_mesh_record_to_combined_bevy_mesh,
    x_submesh_record_to_bevy_mesh,
};
use opts_bevy::OptsMeshPlugin;
use opts_model::{
    O3dRecord, O3dVertexRecord, XFrameRecord, XMaterialRecord, XMeshRecord, XSubMeshRecord,
    XVertexRecord,
};

mod o3d_colors;
mod o3d_conversion;
mod plugin;
mod x_meshes;
