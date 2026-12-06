//! Scenery scan: parses one `.sco` file with `opts-omsi` and returns the [`SceneryRecord`] that
//! the catalogue and the importer read (friendly name, meshes, materials, lights, surface flags
//! and referenced files). The light and base-surface copies are in [`light`] and [`surface`].

mod light;
mod surface;

pub use light::light_from_sco;
pub use surface::base_surface_from_parsed;

use opts_model::{MaterialRef, MeshRef, SceneryRecord};
use opts_omsi::formats::scenery::{SceneryObject, ScoMaterial, ScoMesh};

use crate::ScanError;

/// Parses the bytes of a `.sco` file into a [`SceneryRecord`].
///
/// # Errors
/// The bytes are not a readable scenery object.
pub fn scenery_from_bytes(bytes: &[u8]) -> Result<SceneryRecord, ScanError> {
    let sco = SceneryObject::parse(bytes).map_err(|e| ScanError(e.to_string()))?;
    Ok(scenery_from_object(&sco))
}

/// Converts a parsed scenery object into its native record.
#[must_use]
pub fn scenery_from_object(sco: &SceneryObject) -> SceneryRecord {
    SceneryRecord {
        friendly_name: sco.friendly_name.clone(),
        meshes: sco.meshes.iter().map(mesh_ref).collect(),
        collision_meshes: sco.collision_meshes.clone(),
        spline_profiles: sco
            .spline_helpers
            .iter()
            .map(|h| h.profile_file.clone())
            .collect(),
        scripts: sco.scripts.clone(),
        varnamelists: sco.varnamelists.clone(),
        stringvarnamelists: sco.stringvarnamelists.clone(),
        constfiles: sco.constfiles.clone(),
        sound: sco.sound.clone(),
        tree_texture: sco.tree.as_ref().map(|t| t.texture.clone()),
        lights: sco.lights.iter().map(light_from_sco).collect(),
        surface: sco.surface,
        crossing_deformation: sco.crossing_deformation.clone(),
    }
}

/// One visual mesh with its materials.
fn mesh_ref(mesh: &ScoMesh) -> MeshRef {
    MeshRef {
        file: mesh.file.clone(),
        materials: mesh.materials.iter().map(material_ref).collect(),
    }
}

/// The texture files of one material.
fn material_ref(m: &ScoMaterial) -> MaterialRef {
    MaterialRef {
        texture: m.texture.clone(),
        light_map: m.light_map.clone(),
        night_map: m.night_map.clone(),
        env_map_texture: m.env_map.as_ref().map(|(texture, _)| texture.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCO: &str = "[friendlyname]\nBank\n[groups]\n1\nParks\n[mesh]\nbank.o3d\n[matl]\nwood.bmp\n0\n[matl_lightmap]\nlm.bmp\n[matl_nightmap]\nnm.bmp\n[matl_envmap]\nenv.bmp\n0.5\n[collision_mesh]\ncoll.o3d\n[tree]\nleaf.tga\n20\n30\n0.7\n1.0\n";

    #[test]
    fn a_scenery_object_yields_its_name_meshes_and_material_textures() {
        let r = scenery_from_bytes(SCO.as_bytes()).unwrap();
        assert_eq!(r.friendly_name.as_deref(), Some("Bank"));
        assert_eq!(r.meshes.len(), 1);
        assert_eq!(r.meshes[0].file, "bank.o3d");
        assert_eq!(
            r.meshes[0].materials,
            vec![MaterialRef {
                texture: "wood.bmp".into(),
                light_map: Some("lm.bmp".into()),
                night_map: Some("nm.bmp".into()),
                env_map_texture: Some("env.bmp".into()),
            }]
        );
        assert_eq!(r.collision_meshes, vec!["coll.o3d"]);
        assert_eq!(r.tree_texture.as_deref(), Some("leaf.tga"));
    }

    #[test]
    fn lights_surface_flag_and_crossing_base_come_from_the_parser() {
        let r = scenery_from_bytes(
            b"[surface]\n[light_enh]\n1\n2\n3\n255\n128\n0\n0.5\nlamp\n[crossing_heightdeformation]\nbase.o3d\n",
        )
        .unwrap();
        assert!(r.surface);
        assert_eq!(r.crossing_deformation.as_deref(), Some("base.o3d"));
        assert_eq!(r.lights.len(), 1);
        assert_eq!(r.lights[0].variable, "lamp");
    }

    #[test]
    fn an_object_without_a_name_has_no_friendly_name() {
        let r = scenery_from_bytes(b"[mesh]\na.o3d\n").unwrap();
        assert_eq!(r.friendly_name, None);
        assert_eq!(r.meshes[0].materials, Vec::new());
    }
}
