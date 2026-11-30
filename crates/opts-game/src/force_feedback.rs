//! Force feedback of the player's vehicle (M-0102): the vehicle's scripts write `FF_Vib_Amp` and
//! `FF_Vib_Period`, and this module hands the pair to a [`ForceFeedbackDevice`].
//!
//! OPTS has no controller backend yet, so the default device is [`NoForceFeedback`]: the values
//! are read and dropped, and the simulation is the same with or without a controller. A backend
//! is an owner decision (which input library or platform API, and the scale of the amplitude).

use bevy::prelude::*;
use opts_bevy::{PlayerVehicle, VehicleScripts};

/// Largest amplitude a device is asked for; a script value above it is clamped.
pub const MAX_AMPLITUDE: f32 = 1.0;

/// A controller that vibrates. `amplitude` is in `0.0..=MAX_AMPLITUDE`, `period` is not below 0.
pub trait ForceFeedbackDevice: Send + Sync + 'static {
    /// Sets the vibration; called only when the pair changes.
    fn set_vibration(&mut self, amplitude: f32, period: f32);
}

/// The device of a session without a controller: it takes the values and does nothing.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoForceFeedback;

impl ForceFeedbackDevice for NoForceFeedback {
    fn set_vibration(&mut self, _amplitude: f32, _period: f32) {}
}

/// The vibration the scripts ask for in one frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vibration {
    /// Amplitude, clamped to `0.0..=MAX_AMPLITUDE` (NaN reads as 0).
    pub amplitude: f32,
    /// Period as the scripts give it, not below 0 (NaN reads as 0).
    pub period: f32,
}

impl Vibration {
    /// Clamps raw script values to what a device accepts.
    #[must_use]
    pub fn clamped(amplitude: f32, period: f32) -> Self {
        let clean = |v: f32, max: f32| if v.is_nan() { 0.0 } else { v.clamp(0.0, max) };
        Self {
            amplitude: clean(amplitude, MAX_AMPLITUDE),
            period: clean(period, f32::MAX),
        }
    }
}

/// Reads `FF_Vib_Amp` and `FF_Vib_Period` of a vehicle's scripts. A vehicle whose scripts never
/// write them reads 0 and 0 (no vibration).
#[must_use]
pub fn vibration_of(scripts: &VehicleScripts) -> Vibration {
    let Ok(engine) = scripts.engine.lock() else {
        return Vibration::default();
    };
    Vibration::clamped(engine.get("ff_vib_amp"), engine.get("ff_vib_period"))
}

/// The device of the session and the last pair it was given.
#[derive(Resource)]
pub struct ForceFeedback {
    device: Box<dyn ForceFeedbackDevice>,
    last: Option<Vibration>,
    /// How many times the device was called (a changed pair only).
    pub sent: u64,
}

impl Default for ForceFeedback {
    fn default() -> Self {
        Self::new(NoForceFeedback)
    }
}

impl ForceFeedback {
    /// Wraps a device; nothing is sent until the first pair is offered.
    #[must_use]
    pub fn new(device: impl ForceFeedbackDevice) -> Self {
        Self {
            device: Box::new(device),
            last: None,
            sent: 0,
        }
    }

    /// Gives the device `v` if it differs from the last pair sent.
    pub fn offer(&mut self, v: Vibration) {
        if self.last == Some(v) {
            return;
        }
        self.device.set_vibration(v.amplitude, v.period);
        self.last = Some(v);
        self.sent += 1;
    }
}

/// Offers the player's vehicle's vibration to the device every frame.
pub fn drive_force_feedback(
    vehicles: Query<&VehicleScripts, With<PlayerVehicle>>,
    mut ff: ResMut<ForceFeedback>,
) {
    let v = vehicles
        .iter()
        .next()
        .map_or(Vibration::default(), vibration_of);
    ff.offer(v);
}

/// Registers the force feedback system with the default (no-op) device.
#[derive(Default)]
pub struct ForceFeedbackPlugin;

impl Plugin for ForceFeedbackPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ForceFeedback>()
            .add_systems(Update, drive_force_feedback);
    }
}
