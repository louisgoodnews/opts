//! Vehicle controller component, player marker, input tuning and wheel visual components.
//!
//! The [`VehicleController`] wraps the authoritative simulation; the other types tag entities
//! and configure how the keyboard and the wheel meshes read it.

use bevy::prelude::*;
use opts_core::formats::vehicles::bus::BusManifest;
use opts_model::VehicleInput;
use opts_sim::vehicle::{
    axle::AxleState,
    inputs::{GearPosition, VehicleInputs},
    VehicleSimulation,
};

/// The body's pose at one fixed step: what the frame interpolates between. Heights, pitch and roll
/// are the simulation's values (the suspension body, where the vehicle has one).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderPose {
    /// Chassis position (m, OMSI ground plane).
    pub position: Vec2,
    /// Chassis heading (rad, OMSI yaw: positive turns left).
    pub heading_rad: f32,
    /// Heave of the body on its springs (m, up positive).
    pub heave_m: f32,
    /// Pitch of the body on its springs (rad, nose up positive).
    pub pitch_rad: f32,
    /// Roll of the body on its springs (rad, right side down positive).
    pub roll_rad: f32,
}

/// Component wrapping an authoritative [`VehicleSimulation`] state for an entity.
#[derive(Component, Debug, Clone)]
pub struct VehicleController {
    /// Authoritative simulation instance from `opts-sim`.
    pub sim: VehicleSimulation,
    /// The pose before the last fixed step. The rendered pose interpolates from it to the current
    /// one by the fraction of the next step that has elapsed ([`VehicleController::render_pose`]),
    /// so motion is smooth at any frame rate (the simulation steps at a fixed rate).
    pub render_prev: Option<RenderPose>,
    /// Cruise-control (Tempomat) state for this vehicle (OPTS-194, decision 0086).
    pub tempomat: opts_sim::Tempomat,
    /// Hint-only lane-keeping assistant state (OPTS-195, decision 0087).
    pub lane_assist: opts_sim::LaneAssist,
}

impl VehicleController {
    /// Constructs a new controller wrapping an existing [`VehicleSimulation`].
    #[must_use]
    pub fn new(sim: VehicleSimulation) -> Self {
        Self {
            sim,
            render_prev: None,
            tempomat: opts_sim::Tempomat::new(),
            lane_assist: opts_sim::LaneAssist::new(),
        }
    }

    /// Constructs a controller with a standard 12-meter transit bus configuration.
    #[must_use]
    pub fn standard_bus(mass_kg: f32, wheelbase_m: f32) -> Self {
        Self::new(VehicleSimulation::new_standard_bus(mass_kg, wheelbase_m))
    }

    /// Constructs a controller from the plain simulation inputs of a vehicle.
    #[must_use]
    pub fn from_input(input: &VehicleInput) -> Self {
        Self::new(VehicleSimulation::from_input(input))
    }

    /// Constructs a controller from a parsed OMSI [`BusManifest`], through
    /// [`Self::from_input`] (the importer fills the inputs from the manifest).
    #[must_use]
    pub fn from_manifest(manifest: &BusManifest) -> Self {
        Self::from_input(&opts_importer::bus::vehicle_input_from_manifest(manifest))
    }

    /// The pose of the simulation now.
    #[must_use]
    pub fn pose(&self) -> RenderPose {
        let ch = &self.sim.chassis;
        let (heave_m, pitch_rad, roll_rad) = self
            .sim
            .body
            .as_ref()
            .map_or((0.0, 0.0, 0.0), |b| (b.heave_m, b.pitch_rad, b.roll_rad));
        RenderPose {
            position: ch.position,
            heading_rad: ch.heading_rad,
            heave_m,
            pitch_rad,
            roll_rad,
        }
    }

    /// The pose to render at `alpha` (0 = the last fixed step, 1 = the next): every value lerped
    /// from [`Self::render_prev`] to the current pose, the heading the short way round. Without a
    /// previous pose the current one is rendered.
    #[must_use]
    pub fn render_pose(&self, alpha: f32) -> RenderPose {
        let curr = self.pose();
        let Some(prev) = self.render_prev else {
            return curr;
        };
        let alpha = alpha.clamp(0.0, 1.0);
        let dh = (curr.heading_rad - prev.heading_rad + std::f32::consts::PI)
            .rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        RenderPose {
            position: prev.position.lerp(curr.position, alpha),
            heading_rad: prev.heading_rad + dh * alpha,
            heave_m: prev.heave_m + (curr.heave_m - prev.heave_m) * alpha,
            pitch_rad: prev.pitch_rad + (curr.pitch_rad - prev.pitch_rad) * alpha,
            roll_rad: prev.roll_rad + (curr.roll_rad - prev.roll_rad) * alpha,
        }
    }

    /// Provides immutable access to active driver inputs.
    #[must_use]
    pub fn inputs(&self) -> &VehicleInputs {
        &self.sim.inputs
    }

    /// Provides mutable access to active driver inputs.
    pub fn inputs_mut(&mut self) -> &mut VehicleInputs {
        &mut self.sim.inputs
    }

    /// Returns the forward road speed in kilometers per hour.
    #[must_use]
    pub fn forward_speed_km_h(&self) -> f32 {
        self.sim.chassis.forward_speed_m_s() * 3.6
    }

    /// Returns the engine rotational speed in revolutions per minute.
    #[must_use]
    pub fn engine_rpm(&self) -> f32 {
        self.sim.drivetrain.current_rpm
    }

    /// Returns the current transmission gear selector position.
    #[must_use]
    pub fn gear(&self) -> GearPosition {
        self.sim.inputs.gear()
    }

    /// Returns slice of axle physical states.
    #[must_use]
    pub fn axles(&self) -> &[AxleState] {
        &self.sim.axles
    }
}

/// Marker component denoting the vehicle currently piloted by the local user.
#[derive(Component, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerVehicle;

/// Tuning parameters for smoothing keyboard driver inputs.
#[derive(Component, Clone, Copy, Debug)]
pub struct VehicleInputConfig {
    /// Acceleration rate of throttle input application in units/sec.
    pub throttle_rate: f32,
    /// Acceleration rate of service brake pedal application in units/sec.
    pub brake_rate: f32,
    /// Angular rate of steering lock application in units/sec.
    pub steering_rate: f32,
    /// Rate at which steering self-centers when no steering key is pressed.
    pub steering_return_rate: f32,
}

impl Default for VehicleInputConfig {
    fn default() -> Self {
        Self {
            throttle_rate: 2.5,
            brake_rate: 3.5,
            steering_rate: 2.0,
            steering_return_rate: 3.0,
        }
    }
}

/// Lateral side position of an individual road wheel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WheelSide {
    /// Left road wheel (+lateral in vehicle coordinates).
    Left,
    /// Right road wheel (-lateral in vehicle coordinates).
    Right,
}

/// Component attached to a child entity representing a 3D road wheel mesh.
#[derive(Component, Clone, Copy, Debug)]
pub struct WheelVisual {
    /// Zero-based index of the parent vehicle axle.
    pub axle_index: usize,
    /// Lateral axle side (Left or Right).
    pub side: WheelSide,
    /// Local rest translation vector relative to the vehicle root entity.
    pub rest_translation: Vec3,
}

impl WheelVisual {
    /// Creates a new wheel visual component.
    #[must_use]
    pub fn new(axle_index: usize, side: WheelSide, rest_translation: Vec3) -> Self {
        Self {
            axle_index,
            side,
            rest_translation,
        }
    }
}
