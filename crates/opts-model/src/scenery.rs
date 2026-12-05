//! The scenery-object record: the facts a catalogue or the importer needs from one scenery object
//! (its friendly name and the files it refers to), free of OMSI's keyword grammar.

/// One material of a mesh and the textures it names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MaterialRef {
    /// Diffuse texture file name (may be empty).
    pub texture: String,
    /// Light map texture file name, when set.
    pub light_map: Option<String>,
    /// Night map texture file name, when set.
    pub night_map: Option<String>,
    /// Environment map texture file name, when set.
    pub env_map_texture: Option<String>,
}

/// One visual mesh of a scenery object and its materials.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MeshRef {
    /// Mesh file name, relative to the object's `model` folder or the object's folder.
    pub file: String,
    /// Materials of the mesh, in file order.
    pub materials: Vec<MaterialRef>,
}

/// A scenery object as the scan sees it: its friendly name and the files it refers to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SceneryRecord {
    /// Name shown in the editor, when the object sets one.
    pub friendly_name: Option<String>,
    /// Visual meshes, in file order.
    pub meshes: Vec<MeshRef>,
    /// Collision mesh file names.
    pub collision_meshes: Vec<String>,
    /// Spline profile file names referenced by spline helpers.
    pub spline_profiles: Vec<String>,
    /// Script file names.
    pub scripts: Vec<String>,
    /// Variable name list file names.
    pub varnamelists: Vec<String>,
    /// String variable name list file names.
    pub stringvarnamelists: Vec<String>,
    /// Constant file names.
    pub constfiles: Vec<String>,
    /// Sound file name, when set.
    pub sound: Option<String>,
    /// Billboard tree texture file name, when the object is a tree.
    pub tree_texture: Option<String>,
}
