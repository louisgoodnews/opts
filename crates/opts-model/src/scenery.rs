//! The scenery-object record: the facts a catalogue or the importer needs from one scenery object
//! (its friendly name and the files it refers to), free of OMSI's keyword grammar.

use crate::model_cfg::{MeshVisibilityRecord, ModelAnimRecord};
use crate::scenery_light::SceneryLightRecord;
use crate::scenery_path::{ScenePathRecord, SplineHelperRecord};
use crate::scenery_signal::TrafficLightGroupRecord;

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

/// One `[maplight]` of a scenery object: a point light of the map at a position in object-local
/// metres, with its colour (0-1 per channel, as written) and radius at full intensity.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MapLightRecord {
    /// Position in object-local metres.
    pub position: [f32; 3],
    /// Colour, 0-1 per channel.
    pub color: [f32; 3],
    /// Radius at full intensity, in metres.
    pub radius: f32,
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
}

/// A scenery object as the scan sees it: its friendly name and the files it refers to.
#[derive(Debug, Clone, Default, PartialEq)]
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
    /// Light effects (`[light_enh]`, `[light_enh_2]`) in declaration order.
    pub lights: Vec<SceneryLightRecord>,
    /// Whether the object acts as a drivable ground surface (`[surface]`).
    pub surface: bool,
    /// Base mesh file name of `[crossing_heightdeformation]`, relative to the `model` folder.
    /// The base surface itself is read from that mesh by the caller (see `BaseSurfaceRecord`).
    pub crossing_deformation: Option<String>,
    /// `[nomaplighting]`: the object is not lit by the map lights.
    pub no_map_lighting: bool,
    /// Vehicle model config file the object names, when set.
    pub model_cfg: Option<String>,
    /// Whether the object is a car park place.
    pub carpark_p: bool,
    /// `[maplight]` lamps of the object, in file order.
    pub map_lights: Vec<MapLightRecord>,
    /// Traffic path lanes (`[path]`, `[path_2]`), in file order.
    pub paths: Vec<ScenePathRecord>,
    /// Spline junction arms (`[splinehelper]`), in file order.
    pub spline_helpers: Vec<SplineHelperRecord>,
    /// `[abs_height]`: the object is stored at absolute height (its base is not raised by the
    /// terrain). Read together with the spline arms by [`SceneryRecord::has_absolute_height`].
    pub abs_height: bool,
    /// Whether the object is a bus stop.
    pub bus_stop: bool,
    /// Traffic-light groups of the object, in file order.
    pub traffic_light_groups: Vec<TrafficLightGroupRecord>,
}

impl SceneryRecord {
    /// Whether the object is stored at absolute height: `abs_height`, or any spline arm (the same
    /// rule as the parser's `SceneryObject::has_absolute_height`).
    #[must_use]
    pub fn has_absolute_height(&self) -> bool {
        self.abs_height || !self.spline_helpers.is_empty()
    }
}
