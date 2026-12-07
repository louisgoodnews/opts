//! The visual-mesh records of a scenery object: one `[mesh]` with its `[matl]` materials (M-0177
//! S9e2). Plain values, copied from the parser's `ScoMesh` and `ScoMaterial`.

use crate::model_cfg::{MeshVisibilityRecord, ModelAnimRecord};

/// One material of a mesh and the textures it names.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MaterialRef {
    /// Diffuse texture file name (may be empty).
    pub texture: String,
    /// Light map texture file name, when set.
    pub light_map: Option<String>,
    /// Night map texture file name, when set.
    pub night_map: Option<String>,
    /// Environment map texture file name, when set.
    pub env_map_texture: Option<String>,
    /// Slot index of the material (`[matl]` order within its mesh).
    pub material_index: usize,
    /// Alpha mode of the material, as the parser reads it, when set.
    pub alpha_mode: Option<u32>,
    /// Script variable that drives the light map, when set.
    pub light_map_variable: Option<String>,
    /// Whether the material is a transparent map.
    pub trans_map: bool,
    /// Text texture index of the material, when set.
    pub text_texture: Option<usize>,
    /// Environment map factor (the number after the environment map texture), when set.
    pub env_map_factor: Option<f32>,
    /// Whether the environment map is also a mask.
    pub env_map_mask: bool,
    /// Whether the material does not write depth.
    pub no_z_write: bool,
    /// Whether the material does not test depth.
    pub no_z_check: bool,
    /// Free texture file name, when set.
    pub free_tex: Option<String>,
    /// Texture change `(variable, slot, texture)`, when set.
    pub matl_change: Option<(String, usize, String)>,
    /// Alpha scale variable, when set.
    pub alpha_scale: Option<String>,
}

/// One visual mesh of a scenery object and its materials.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MeshRef {
    /// Mesh file name, relative to the object's `model` folder or the object's folder.
    pub file: String,
    /// Materials of the mesh, in file order.
    pub materials: Vec<MaterialRef>,
    /// `[lod]` threshold in force where the mesh is declared, when set.
    pub lod_threshold: Option<f32>,
    /// Visibility rule (`[visible]`): drawn while the variable has the value.
    pub visible: Option<MeshVisibilityRecord>,
    /// Animations (`[newanim]`) of the mesh, in file order.
    pub animations: Vec<ModelAnimRecord>,
    /// `[onlyeditor]` after the mesh: an editor helper, not drawn in the game.
    pub only_editor: bool,
    /// `[mouseevent]` trigger name, when set.
    pub mouse_event: Option<String>,
    /// `cast_shadow` of the mesh, when set.
    pub cast_shadow: Option<bool>,
    /// Text texture indices of the mesh (`[texttexture]` slots), in file order.
    pub text_texture_indices: Vec<usize>,
}
