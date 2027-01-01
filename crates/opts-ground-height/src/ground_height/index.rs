//! The ground index: the resident tiles' plates, terrain and road samples, by cell.

use super::*;

/// A surface plate's triangle with the tile it came from.
pub(super) type TilePlateTri = (
    (i32, i32),
    std::sync::Arc<super::super::plate_surf::SurfTri>,
);

/// A road sample with the tile it came from.
pub(super) type TileSample = ((i32, i32), RoadSample);

/// Road surfaces and terrain of the resident tiles, in the session frame (metres relative to the
/// start tile's corner, OMSI axes).
pub struct GroundIndex {
    /// The drivable surfaces of `[surface]` objects (junction and street plates): boxes whose top
    /// is the ground, per tile.
    pub(super) plates: ColliderGrid<(i32, i32)>,
    /// The terrain of the resident tiles: the one height service the game samples (OPTS-071).
    pub(super) terrain: GroundElevationQuery,
    pub(super) cells: HashMap<(i32, i32), Vec<TileSample>>,
    pub start_tile: (i32, i32),
    pub grid: TileGrid,
    /// The strips with a height map of each spline profile (by `.sli` name, M-0146).
    pub(super) surf: HashMap<String, std::sync::Arc<Vec<opts_road_surf::TexStrip>>>,
    /// The upward triangles of the surface plates by cell, with their tile (M-0146).
    pub(super) plate_tris: HashMap<(i32, i32), Vec<TilePlateTri>>,
}

impl opts_bevy::bevy::ecs::component::Component for GroundIndex {
    const STORAGE_TYPE: opts_bevy::bevy::ecs::component::StorageType =
        opts_bevy::bevy::ecs::component::StorageType::SparseSet;
    type Mutability = opts_bevy::bevy::ecs::component::Mutable;

    // As `#[derive(Resource)]` generated: the resource's component id, and the `IsResource`
    // marker that Bevy 0.20 requires on the entity holding each resource.
    fn register_required_components(
        _component_id: opts_bevy::bevy::ecs::component::ComponentId,
        required_components: &mut opts_bevy::bevy::ecs::component::RequiredComponentsRegistrator,
    ) {
        let resource_component_id = if let Some(id) = required_components
            .components_registrator()
            .component_id::<GroundIndex>()
        {
            id
        } else {
            required_components
                .components_registrator()
                .register_component::<GroundIndex>()
        };
        required_components.register_required::<opts_bevy::bevy::ecs::resource::IsResource>(
            move || opts_bevy::bevy::ecs::resource::IsResource::new(resource_component_id),
        );
    }
}

impl opts_bevy::bevy::ecs::resource::Resource for GroundIndex {}

impl Default for GroundIndex {
    fn default() -> Self {
        Self {
            plates: ColliderGrid::new(CELL_M),
            terrain: GroundElevationQuery::default(),
            cells: HashMap::new(),
            start_tile: (0, 0),
            grid: TileGrid::default(),
            surf: HashMap::new(),
            plate_tris: HashMap::new(),
        }
    }
}

pub(super) fn cell_of(x: f32, y: f32) -> (i32, i32) {
    ((x / CELL_M).floor() as i32, (y / CELL_M).floor() as i32)
}
