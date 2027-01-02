//! # `opts-sim-powertrain`: electric drive
//!
//! A traction battery, an inverter and a permanent-magnet motor as a pure model (decision 0102, OPTS-363, slice 1).
//! No game wiring, no Bevy, no file access, no clock and no random numbers. The specification is
//! `docs/src/simulation/electric-drive.md`.
//!
//! [`step()`] advances a [`DriveState`] by one fixed step. Torque and speed are positive forwards; power and current
//! are positive when they leave the battery. All values are SI units in `f64`, because the change of charge in one
//! 64 Hz step is close to the resolution of an `f32`.
//!
//! ## Choices that decision 0102 leaves open
//!
//! - **Demand.** The demand is a share of the torque at the full inverter current and is then clipped to what the
//!   speed and the battery allow. The same demand therefore means the same torque at every speed below the limits.
//! - **Braking is stated by the host** ([`DriveInputs::braking`]). A signed demand alone cannot tell braking from
//!   driving against a roll-back on a hill: the first has to fade out at standstill, the second must not. While
//!   braking, only the size of the demand counts and the torque never acts in the direction of motion, so a rest of
//!   drive torque is dropped at once and not through the lag.
//! - **Traction share.** The ASR share scales the demanded torque and its limit, and only while not braking.
//! - **Most useful brake torque.** Brake torque stops where more of it would return less energy (copper loss), also
//!   when the battery could take it.
//! - **Iron and friction loss** is one term, proportional to the square of the speed.
//! - **When the supply is too small**, the drive torque gives way first, then the auxiliaries are shed. If even the
//!   losses of the drive cannot be supplied, or the voltage is too low to control the motor at this speed, the
//!   inverter blocks: no current flows and the shaft carries the iron and friction loss as a small drag torque.
//! - **Generator power that nothing can take** is refused; [`DriveOutputs::generator_power`] is the accepted part.
//! - **Charge window.** The current is limited so that one step ends at the edge of the window at most.
//! - **Consumption modes** scale only the change of charge ([`ConsumptionMode`]). Both balances use the unscaled
//!   current and hold in every mode.
//! - **Battery current** is computed as `2P / (U + sqrt(U^2 - 4*R0*P))`, which equals the formula of the decision and
//!   does not lose digits at small power.
//! - **Ambient temperature** is not an input yet, because nothing reads it before the heat model of slice 1b.

#![deny(unsafe_code)]
#![warn(missing_docs)]

pub mod battery;
pub mod brake;
pub mod data;
pub mod error;
pub mod inverter;
mod limits;
pub mod mode;
pub mod motor;
mod operating;
pub mod spec;
pub mod step;

pub use battery::{BatterySpec, CellPoint, PowerWindow};
pub use brake::{BrakeSpec, BrakeSplit};
pub use data::first_bus;
pub use error::SpecError;
pub use inverter::InverterSpec;
pub use limits::ActiveLimit;
pub use mode::ConsumptionMode;
pub use motor::MotorSpec;
pub use spec::{CheckedSpec, DriveSpec, GearSpec};
pub use step::{step, DriveInputs, DriveOutputs, DriveState};
