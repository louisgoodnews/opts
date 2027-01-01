//! ECS component, resource, and state definitions for the in-game simulation session (split out
//! of `opts-game-state`, OPTS-084, which re-exports this crate as `in_game::types`).

use opts_bevy::bevy::prelude::*;

/// Marker component attached to any entity spawned during an active in-game session.
///
/// Ensures comprehensive teardown and zero entity leakage when navigating back to menus.
#[derive(Debug, Clone, Copy, Default)]
pub struct InGameEntity;

impl opts_bevy::bevy::ecs::component::Component for InGameEntity {
    const STORAGE_TYPE: opts_bevy::bevy::ecs::component::StorageType =
        opts_bevy::bevy::ecs::component::StorageType::Table;
    type Mutability = opts_bevy::bevy::ecs::component::Mutable;
}

/// Marker component for the 3D in-game simulation camera.
#[derive(Debug, Clone, Copy, Default)]
pub struct InGameCamera;

impl opts_bevy::bevy::ecs::component::Component for InGameCamera {
    const STORAGE_TYPE: opts_bevy::bevy::ecs::component::StorageType =
        opts_bevy::bevy::ecs::component::StorageType::Table;
    type Mutability = opts_bevy::bevy::ecs::component::Mutable;
}

/// Staged lifecycle phases governing progressive world assembly and loading telemetry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoadStage {
    /// Initializing engine coordinates, viewport, and physics timestep.
    #[default]
    InitEngine,
    /// Constructing 3D asphalt terrain, road networks, and scenery anchors.
    BuildTerrain,
    /// Synthesizing solar lighting angles, sky illumination, and atmospheric weather.
    SetupAtmosphere,
    /// Instantiating player vehicle chassis, livery materials, and Ackermann axles.
    SpawnVehicle,
    /// Calibrating driver controls, instrumentation, and tracking camera rig.
    CalibrateControls,
    /// World fully synthesized and ready for immediate driver control.
    Ready,
    /// Nothing usable was loaded; the loading screen offers retry, another choice and back.
    Failed,
}

/// Resource tracking asynchronous loading progression, telemetry text, and phase transitions.
#[derive(Debug, Clone)]
pub struct SimulationLoadState {
    /// Active loading phase.
    pub stage: LoadStage,
    /// Fractional completion ratio (0.0 to 1.0).
    pub progress: f32,
    /// Seconds elapsed in the active stage.
    pub stage_elapsed: f32,
    /// Map tiles loaded so far.
    pub tiles_done: usize,
    /// Map tiles asked for.
    pub tiles_total: usize,
    /// Protected vehicle models still being decoded.
    /// The catalogue is still being built (first start); nothing can be resolved yet.
    pub waiting_for_catalogue: bool,
    /// Whether all simulation assets and entities have been successfully synthesized.
    pub is_complete: bool,
    /// Grace period timer before auto-transitioning from ready to active simulation.
    pub auto_launch_delay: f32,
    /// Guard flags preventing redundant entity instantiation during stage updates.
    pub world_spawned: bool,
    pub atmosphere_spawned: bool,
    pub vehicle_spawned: bool,
    pub camera_spawned: bool,
    pub hud_spawned: bool,
}

impl opts_bevy::bevy::ecs::component::Component for SimulationLoadState {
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
            .component_id::<SimulationLoadState>()
        {
            id
        } else {
            required_components
                .components_registrator()
                .register_component::<SimulationLoadState>()
        };
        required_components.register_required::<opts_bevy::bevy::ecs::resource::IsResource>(
            move || opts_bevy::bevy::ecs::resource::IsResource::new(resource_component_id),
        );
    }
}

impl opts_bevy::bevy::ecs::resource::Resource for SimulationLoadState {}

impl Default for SimulationLoadState {
    fn default() -> Self {
        Self {
            stage: LoadStage::InitEngine,
            progress: 0.05,
            stage_elapsed: 0.0,
            tiles_done: 0,
            tiles_total: 0,
            waiting_for_catalogue: false,
            is_complete: false,
            auto_launch_delay: 0.6,
            world_spawned: false,
            atmosphere_spawned: false,
            vehicle_spawned: false,
            camera_spawned: false,
            hud_spawned: false,
        }
    }
}

/// Snapshot of the active transit session configuration parameters.
#[derive(Debug, Clone, Default)]
pub struct InGameSessionInfo {
    pub map_name: String,
    pub entry_point: String,
    /// The vehicle line of the loading screen, fixed when the session is entered.
    pub vehicle_name: String,
    /// The session starts without a vehicle (the loading screen says so).
    pub vehicle_none: bool,
    pub livery_name: String,
    pub weather_preset: String,
    pub start_hour: u32,
    pub start_minute: u32,
    pub sim_elapsed_seconds: f32,
}

impl opts_bevy::bevy::ecs::component::Component for InGameSessionInfo {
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
            .component_id::<InGameSessionInfo>()
        {
            id
        } else {
            required_components
                .components_registrator()
                .register_component::<InGameSessionInfo>()
        };
        required_components.register_required::<opts_bevy::bevy::ecs::resource::IsResource>(
            move || opts_bevy::bevy::ecs::resource::IsResource::new(resource_component_id),
        );
    }
}

impl opts_bevy::bevy::ecs::resource::Resource for InGameSessionInfo {}

pub mod ui;
pub use ui::*;
