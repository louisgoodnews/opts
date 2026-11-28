//! Loading-screen and in-game HUD UI marker components. Re-exported from the crate root.

// ============================================================================
// Loading Screen UI Markers
// ============================================================================

/// Marker component for the full-viewport root node of the loading screen.
#[derive(Debug, Clone, Copy, Default)]
pub struct LoadingScreenRoot;

impl opts_bevy::bevy::ecs::component::Component for LoadingScreenRoot {
    const STORAGE_TYPE: opts_bevy::bevy::ecs::component::StorageType =
        opts_bevy::bevy::ecs::component::StorageType::Table;
    type Mutability = opts_bevy::bevy::ecs::component::Mutable;
}

/// Marker component for the filled visual bar inside the linear progress indicator.
#[derive(Debug, Clone, Copy, Default)]
pub struct ProgressBarFill;

impl opts_bevy::bevy::ecs::component::Component for ProgressBarFill {
    const STORAGE_TYPE: opts_bevy::bevy::ecs::component::StorageType =
        opts_bevy::bevy::ecs::component::StorageType::Table;
    type Mutability = opts_bevy::bevy::ecs::component::Mutable;
}

/// Marker component for the "Cancel & Return to Menu" button on the loading screen.
#[derive(Debug, Clone, Copy, Default)]
pub struct CancelLoadingBtn;

impl opts_bevy::bevy::ecs::component::Component for CancelLoadingBtn {
    const STORAGE_TYPE: opts_bevy::bevy::ecs::component::StorageType =
        opts_bevy::bevy::ecs::component::StorageType::Table;
    type Mutability = opts_bevy::bevy::ecs::component::Mutable;
}

// ============================================================================
// In-Game Driving Telemetry HUD Markers
// ============================================================================

/// Marker component for the root container of the in-game HUD overlay.
#[derive(Debug, Clone, Copy, Default)]
pub struct InGameHudRoot;

impl opts_bevy::bevy::ecs::component::Component for InGameHudRoot {
    const STORAGE_TYPE: opts_bevy::bevy::ecs::component::StorageType =
        opts_bevy::bevy::ecs::component::StorageType::Table;
    type Mutability = opts_bevy::bevy::ecs::component::Mutable;
}

/// Marker component for the digital speedometer readout in the HUD.
#[derive(Debug, Clone, Copy, Default)]
pub struct SpeedometerText;

impl opts_bevy::bevy::ecs::component::Component for SpeedometerText {
    const STORAGE_TYPE: opts_bevy::bevy::ecs::component::StorageType =
        opts_bevy::bevy::ecs::component::StorageType::Table;
    type Mutability = opts_bevy::bevy::ecs::component::Mutable;
}

/// Marker component for the engine RPM readout in the HUD.
#[derive(Debug, Clone, Copy, Default)]
pub struct TachometerText;

impl opts_bevy::bevy::ecs::component::Component for TachometerText {
    const STORAGE_TYPE: opts_bevy::bevy::ecs::component::StorageType =
        opts_bevy::bevy::ecs::component::StorageType::Table;
    type Mutability = opts_bevy::bevy::ecs::component::Mutable;
}

/// Marker component for the transmission gear selector indicator in the HUD.
#[derive(Debug, Clone, Copy, Default)]
pub struct GearIndicatorText;

impl opts_bevy::bevy::ecs::component::Component for GearIndicatorText {
    const STORAGE_TYPE: opts_bevy::bevy::ecs::component::StorageType =
        opts_bevy::bevy::ecs::component::StorageType::Table;
    type Mutability = opts_bevy::bevy::ecs::component::Mutable;
}

/// Marker component for the parking brake indicator in the HUD.
#[derive(Debug, Clone, Copy, Default)]
pub struct HandbrakeIndicatorText;

impl opts_bevy::bevy::ecs::component::Component for HandbrakeIndicatorText {
    const STORAGE_TYPE: opts_bevy::bevy::ecs::component::StorageType =
        opts_bevy::bevy::ecs::component::StorageType::Table;
    type Mutability = opts_bevy::bevy::ecs::component::Mutable;
}

/// Marker component for the simulation clock readout in the HUD.
#[derive(Debug, Clone, Copy, Default)]
pub struct HudClockText;

impl opts_bevy::bevy::ecs::component::Component for HudClockText {
    const STORAGE_TYPE: opts_bevy::bevy::ecs::component::StorageType =
        opts_bevy::bevy::ecs::component::StorageType::Table;
    type Mutability = opts_bevy::bevy::ecs::component::Mutable;
}

/// Marker component for the camera view mode indicator in the HUD.
#[derive(Debug, Clone, Copy, Default)]
pub struct CameraModeText;

impl opts_bevy::bevy::ecs::component::Component for CameraModeText {
    const STORAGE_TYPE: opts_bevy::bevy::ecs::component::StorageType =
        opts_bevy::bevy::ecs::component::StorageType::Table;
    type Mutability = opts_bevy::bevy::ecs::component::Mutable;
}

/// Marker component for the "Exit to Menu" button in the HUD.
#[derive(Debug, Clone, Copy, Default)]
pub struct PauseMenuBtn;

impl opts_bevy::bevy::ecs::component::Component for PauseMenuBtn {
    const STORAGE_TYPE: opts_bevy::bevy::ecs::component::StorageType =
        opts_bevy::bevy::ecs::component::StorageType::Table;
    type Mutability = opts_bevy::bevy::ecs::component::Mutable;
}
