//! Level-of-detail groups and meshes of a model configuration.

use opts_model::model_cfg::{
    MeshBoneRecord, MeshVisibilityRecord, ModelLodRecord, ModelMeshRecord, ViewpointFlags,
};
use opts_omsi::formats::vehicles::model::{MeshBone, MeshVisibility, ModelLod, ModelMesh};

use super::anim::anim;
use super::lights::{interior, spot};
use super::material::material;

/// A level-of-detail group.
pub(super) fn lod(l: &ModelLod) -> ModelLodRecord {
    ModelLodRecord {
        threshold: l.threshold,
        meshes: l.meshes.iter().map(mesh).collect(),
    }
}

/// A mesh with its properties.
pub(super) fn mesh(m: &ModelMesh) -> ModelMeshRecord {
    ModelMeshRecord {
        path: m.path.clone(),
        viewpoint: ViewpointFlags::new(m.viewpoint.raw()),
        illumination_interior: m.illumination_interior,
        visibility: m.visibility.iter().map(visibility).collect(),
        mouseevent: m.mouseevent.clone(),
        mesh_ident: m.mesh_ident.clone(),
        animparent: m.animparent.clone(),
        smoothskin: m.smoothskin,
        bones: m.bones.iter().map(bone).collect(),
        isshadow: m.isshadow,
        anims: m.anims.iter().map(anim).collect(),
        materials: m.materials.iter().map(material).collect(),
        interior_lights: m.interior_lights.iter().map(interior).collect(),
        spotlights: m.spotlights.iter().map(spot).collect(),
        unknown_fields: m.unknown_fields.clone(),
    }
}

fn visibility(v: &MeshVisibility) -> MeshVisibilityRecord {
    MeshVisibilityRecord {
        variable: v.variable.clone(),
        expected_value: v.expected_value,
    }
}

fn bone(b: &MeshBone) -> MeshBoneRecord {
    MeshBoneRecord {
        name: b.name.clone(),
        index: b.index,
    }
}
