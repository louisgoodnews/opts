//! Meshes of a vehicle model: the mesh with its visibility, bone and material rules, and the
//! LOD group that holds it.

use super::anim::ModelAnimRecord;
use super::light::{InteriorLightRecord, SpotlightRecord};
use super::material::ModelMaterialRecord;
use super::viewpoint::ViewpointFlags;
use std::collections::BTreeMap;

/// A visibility rule of a mesh (`visible`): drawn while the variable has the value.
#[derive(Debug, Clone, PartialEq)]
pub struct MeshVisibilityRecord {
    /// Script variable.
    pub variable: String,
    /// Value the variable must equal.
    pub expected_value: f32,
}

/// A bone of a mesh (`setbone`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeshBoneRecord {
    /// Bone name.
    pub name: String,
    /// Bone index; human skeleton slots are negative, vehicle bones non-negative.
    pub index: i32,
}

/// A mesh of a model: the `.o3d` path and its properties.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelMeshRecord {
    /// Path of the mesh file as written.
    pub path: String,
    /// Camera viewpoints the mesh is drawn in (`viewpoint`).
    pub viewpoint: ViewpointFlags,
    /// Interior illumination values (`illumination_interior`), when set.
    pub illumination_interior: Option<[i32; 4]>,
    /// Visibility rules (`visible`), in file order.
    pub visibility: Vec<MeshVisibilityRecord>,
    /// Mouse event name (`mouseevent`), when set.
    pub mouseevent: Option<String>,
    /// Mesh identifier (`mesh_ident`), when set.
    pub mesh_ident: Option<String>,
    /// Parent animation mesh (`animparent`), when set.
    pub animparent: Option<String>,
    /// Whether the skin is smoothed (`smoothskin`).
    pub smoothskin: bool,
    /// Bones (`setbone`), in file order.
    pub bones: Vec<MeshBoneRecord>,
    /// Whether the mesh casts a shadow flag is set (`isshadow`).
    pub isshadow: bool,
    /// Animations (`newanim`), in file order.
    pub anims: Vec<ModelAnimRecord>,
    /// Materials, in file order.
    pub materials: Vec<ModelMaterialRecord>,
    /// Interior lights declared on this mesh.
    pub interior_lights: Vec<InteriorLightRecord>,
    /// Spotlights declared on this mesh.
    pub spotlights: Vec<SpotlightRecord>,
    /// Keywords that were not understood, kept as written.
    pub unknown_fields: BTreeMap<String, Vec<Vec<String>>>,
}

impl ModelMeshRecord {
    /// A mesh with the given path and no properties set; the same defaults the parser uses.
    #[must_use]
    pub fn new(path: String) -> Self {
        Self {
            path,
            viewpoint: ViewpointFlags::ALWAYS,
            illumination_interior: None,
            visibility: Vec::new(),
            mouseevent: None,
            mesh_ident: None,
            animparent: None,
            smoothskin: false,
            bones: Vec::new(),
            isshadow: false,
            anims: Vec::new(),
            materials: Vec::new(),
            interior_lights: Vec::new(),
            spotlights: Vec::new(),
            unknown_fields: BTreeMap::new(),
        }
    }
}

/// A level-of-detail group of a model (`[LOD]`, or the implicit first group).
#[derive(Debug, Clone, PartialEq)]
pub struct ModelLodRecord {
    /// Distance threshold of the group.
    pub threshold: f32,
    /// Meshes of the group, in file order.
    pub meshes: Vec<ModelMeshRecord>,
}
