//! `opts-model`: the **native** OPTS content model and its TOML form
//! ([ADR-0014](../../docs/src/adr/0014-data-model-separation.md)).
//!
//! This is what the engine crates (`opts-bevy`, `opts-sim`, `opts-traffic`, `opts-game`) are
//! meant to read. It knows nothing of OMSI: the legacy readers live in `opts-omsi` and the
//! conversion in `opts-importer`; the two never depend on each other, only on `opts-types`.
//!
//! The schema grows with the consumers' migration and with the vehicle profiles of Phase 14.
//! [`source::ContentSource`] is how the engine asks for content without knowing where it comes
//! from.

#![warn(missing_docs)]
#![deny(unsafe_code)]

pub mod base_surface;
pub mod bus;
pub mod bus_camera;
pub mod bus_model;
pub mod density;
pub mod font;
pub mod human;
pub mod keyboard;
pub mod map;
pub mod map_spline;
pub mod map_terrain;
pub mod map_tile;
pub mod map_tile_attach;
pub mod map_tile_rules;
pub mod mesh_o3d;
pub mod mesh_x;
pub mod model_cfg;
pub mod native_tile;
pub mod native_tile_toml;
pub mod pack;
pub mod pack_validate;
pub mod project_manifest;
pub mod route_hof;
pub mod route_timetable;
pub mod route_timetable_tree;
pub mod scenery;
pub mod scenery_data;
pub mod scenery_light;
pub mod scenery_mesh;
pub mod scenery_path;
pub mod scenery_signal;
pub mod schema_registry;
pub mod source;
pub mod spline;
pub mod spline_profile;
pub mod vehicle;
pub mod vehicle_input;
pub mod weather;
pub mod weather_folder;

pub use base_surface::BaseSurfaceRecord;
pub use bus::{BusIdentity, BusRecord};
pub use bus_camera::{BusCamera, BusCameraSet, BusMirrorCamera};
pub use bus_model::BusModelRecord;
pub use density::{day, DensityProfileRecord};
pub use font::{OftChar, OftFile, OftFont};
pub use human::{HumanLinksRecord, HumanProfileRecord, WalkParamsRecord, EYE_BELOW_CROWN_M};
pub use keyboard::{KeyBindingRecord, KeySection, KeyboardConfigRecord};
pub use map::{MapEntryPointRecord, MapRecord};
pub use map_spline::MapSplineInstanceRecord;
pub use map_terrain::{MapTerrainRecord, MapWaterRecord};
pub use map_tile::{MapObjectRecord, MapTileRecord};
pub use map_tile_attach::{MapAttachedObjectRecord, MapSplineAttachmentRecord, RepeaterLinkRecord};
pub use map_tile_rules::{MapTrafficRuleRecord, RuleOwnerRecord};
pub use mesh_o3d::{
    BoneInfluenceRecord, MeshVertexLayout, O3dChunkRecord, O3dMaterialRecord, O3dRecord,
    O3dVertexRecord,
};
pub use mesh_x::{XFrameRecord, XMaterialRecord, XMeshRecord, XSubMeshRecord, XVertexRecord};
pub use model_cfg::ModelConfigRecord;
pub use native_tile::{NativeObject, NativeTile, NATIVE_TILE_SCHEMA};
pub use native_tile_toml::NativeTileError;
pub use pack::{
    PackAxes, PackError, PackManifest, PackRoots, PartAttachment, VehicleBehaviour, VehicleKind,
    VehicleManifest, PACK_FILE, PACK_SCHEMA, VEHICLE_FILE,
};
pub use pack_validate::{PartManifest, PartPort, PartSlot};
pub use project_manifest::{ManifestError, ProjectManifest, PROJECT_FILE, PROJECT_SCHEMA};
pub use route_hof::{HofBusStop, HofFile, HofRoute, HofTerminus};
pub use route_timetable::{ActiveSchedule, ScheduledStop, TtBusStop};
pub use route_timetable_tree::{
    StnLink, StnLinkEntry, Timetables, TtLine, TtProfile, TtStation, TtTour, TtTourTrip,
    TtTrackEntry, TtTrip,
};
pub use scenery::{MapLightRecord, MaterialRef, MeshRef, SceneryRecord};
pub use scenery_data::{
    AttachmentRecord, BoundingBoxRecord, CtcRecord, TextTextureRecord, TreeRecord,
};
pub use scenery_light::SceneryLightRecord;
pub use scenery_path::{ScenePathRecord, SplineHelperRecord};
pub use scenery_signal::{TrafficLightGroupRecord, TrafficPhaseRecord, TrafficProgramRecord};
pub use schema_registry::{SchemaEntry, REGISTRY};
pub use source::{ContentError, ContentSource};
pub use spline::{SplineRecord, SplineTextureRecord, SurfaceSegmentRecord};
pub use spline_profile::{
    SplineGraphicalProfileRecord, SplineHeightProfileRecord, SplinePathRecord,
    SplineProfilePointRecord, SplineRailEnhRecord,
};
pub use vehicle::{AxleDefinition, VehicleDefinition};
pub use vehicle_input::{AxleInput, VehicleInput};
pub use weather::{CloudLayer, Fog, Precip, PrecipKind, Temperature, WeatherFile, Wind};
pub use weather_folder::{
    CloudCover, CloudType, CloudTypes, PresetFile, WeatherFolder, WeatherText,
};
