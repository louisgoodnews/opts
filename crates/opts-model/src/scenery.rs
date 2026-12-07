//! The scenery-object record: the facts a catalogue or the importer needs from one scenery object
//! (its friendly name and the files it refers to), free of OMSI's keyword grammar.

use crate::scenery_data::{
    AttachmentRecord, BoundingBoxRecord, CtcRecord, TextTextureRecord, TreeRecord,
};
use crate::scenery_light::SceneryLightRecord;
pub use crate::scenery_mesh::{MaterialRef, MeshRef};
use crate::scenery_path::{ScenePathRecord, SplineHelperRecord};
use crate::scenery_signal::{TrafficLightGroupRecord, TrafficProgramRecord};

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
    /// Billboard tree definition (`[tree]`), when the object is a tree.
    pub tree: Option<TreeRecord>,
    /// Bounding box (`[bounding_box]`), when set.
    pub bounding_box: Option<BoundingBoxRecord>,
    /// Attachment points (`[new_attachment]`) for objects placed with `[attachObj]`, in file order.
    pub attachments: Vec<AttachmentRecord>,
    /// Number of positions of the rail points the object is (`[switch]`); 0 for other objects.
    pub switch_positions: u32,
    /// Text texture render definitions (`[texttexture]`, `[texttexture_enh]`), in file order.
    pub text_textures: Vec<TextTextureRecord>,
    /// Change-the-colour picker (`[ctc]`), when set.
    pub ctc: Option<CtcRecord>,
    /// Change-the-colour texture catalogue entries `(label, file)`, in file order.
    pub ctc_textures: Vec<(String, String)>,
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
    /// Editor category hierarchy, top category first.
    pub groups: Vec<String>,
    /// Complexity draw-priority classification (0 = very important .. 3 = detail), when set.
    pub complexity: Option<u32>,
    /// Editor-only before any mesh: no mesh of the object is drawn in the game.
    pub only_editor: bool,
    /// Depot marker: the object may be a depot place (see the importer's `is_depot_place`).
    pub depot: bool,
    /// Whether the object can be joined with neighbours in the editor.
    pub joinable: bool,
    /// Whether the object is a route help arrow.
    pub is_help_arrow: bool,
    /// Whether the object is anchored to the terrain grid.
    pub fixed: bool,
    /// Global collision disabled flag.
    pub no_collision: bool,
    /// Global shadow disabled flag.
    pub no_shadow: bool,
    /// Render pass designation, when set.
    pub render_type: Option<String>,
    /// Night lighting rule classification, when set.
    pub night_map_mode: Option<u32>,
    /// Whether the mesh materials use lightmap UV mappings.
    pub light_map_mapping: bool,
    /// Distance culling size factor, when set.
    pub detail_factor: Option<f32>,
    /// Whether the object is never culled by distance.
    pub no_distance_check: bool,
    /// Whether the object is a traffic light head.
    pub is_traffic_light: bool,
    /// Centre of gravity in object-local metres, when set.
    pub cog: Option<[f32; 3]>,
    /// Breakable pole physics `(stiffness, factor)`, when set.
    pub crashmode_pole: Option<(f32, f32)>,
    /// Passenger cabin layout file (`passengercabin.cfg`), when set.
    pub passenger_cabin: Option<String>,
    /// Problems that did not stop the parse (skipped `[newanim]` or light blocks).
    pub warnings: Vec<String>,
}

impl SceneryRecord {
    /// Whether the object is stored at absolute height: `abs_height`, or any spline arm (the same
    /// rule as the parser's `SceneryObject::has_absolute_height`).
    #[must_use]
    pub fn has_absolute_height(&self) -> bool {
        self.abs_height || !self.spline_helpers.is_empty()
    }

    /// The light program `index` of `[use_traffic_light]`: programs are numbered in declaration
    /// order across all groups, with the group that holds the program (the parser's
    /// `SceneryObject::traffic_light`, as an index over the records).
    #[must_use]
    pub fn traffic_light(
        &self,
        index: usize,
    ) -> Option<(&TrafficLightGroupRecord, &TrafficProgramRecord)> {
        self.traffic_light_groups
            .iter()
            .flat_map(|g| g.programs.iter().map(move |p| (g, p)))
            .nth(index)
    }
}
