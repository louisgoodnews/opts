//! The per-frame drive log: one JSON line per frame with the drive state, for finding jumps and
//! the straightening collapse (OPTS-039, OPTS-040).
//!
//! Started and stopped by the control method `drive.log` (a path starts it, no argument stops it).
//! While it runs, [`record_drive_frame`] writes the state of the player vehicle every frame, with
//! the step since the last frame and a `jump` flag when that step is over the threshold. The
//! frame time is `dt_s`; it is measured in the game, not in the tests.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

use bevy::prelude::*;
use bevy::time::{Real, Time};
use opts_bevy::control::state::{ControlRegistry, Outcome};
use opts_cli::protocol::{code, RpcError};
use serde_json::{json, Value};

use crate::control_drive::drive_state_json;

pub mod jump;

use jump::JumpWatch;

/// A step of more than this many metres in one frame is reported as a jump.
pub const JUMP_THRESHOLD_M: f64 = 2.0;

/// The open log file and the jump watch; the file is `None` while the log is stopped.
#[derive(Resource, Default)]
pub struct DriveLog {
    file: Option<BufWriter<File>>,
    watch: Option<JumpWatch>,
    frames: u64,
    jumps: u64,
}

impl DriveLog {
    /// Whether frames are being written.
    #[must_use]
    pub fn active(&self) -> bool {
        self.file.is_some()
    }

    /// Starts the log in `path`, replacing any log that is running.
    pub fn start(&mut self, path: PathBuf) -> std::io::Result<()> {
        let file = File::create(path)?;
        self.file = Some(BufWriter::new(file));
        self.watch = Some(JumpWatch::new(JUMP_THRESHOLD_M));
        self.frames = 0;
        self.jumps = 0;
        Ok(())
    }

    /// Stops the log and flushes the file.
    pub fn stop(&mut self) {
        if let Some(mut f) = self.file.take() {
            // A failed flush at stop has nowhere to be reported; the lines already written remain.
            let _ = f.flush();
        }
        self.watch = None;
    }

    /// Writes one frame. `step` is the jump length when the frame is a jump.
    fn write_frame(&mut self, state: &Value, dt_s: f64, step: Option<f64>) -> std::io::Result<()> {
        let Some(file) = self.file.as_mut() else {
            return Ok(());
        };
        let line = json!({
            "frame": self.frames,
            "dt_s": dt_s,
            "state": state,
            "step_m": step,
            "jump": step.is_some(),
        });
        writeln!(file, "{line}")?;
        file.flush()?;
        self.frames += 1;
        self.jumps += u64::from(step.is_some());
        Ok(())
    }
}

/// Writes the drive state of this frame while the log runs. Exclusive, because the drive state
/// reads the world.
pub fn record_drive_frame(world: &mut World) {
    if !world.resource::<DriveLog>().active() {
        return;
    }
    let dt_s = world.resource::<Time<Real>>().delta_secs_f64();
    let Some(state) = drive_state_json(world) else {
        return;
    };
    let x = state["x"].as_f64().unwrap_or(f64::NAN);
    let y = state["y"].as_f64().unwrap_or(f64::NAN);
    let mut log = world.resource_mut::<DriveLog>();
    let step = log.watch.as_mut().and_then(|w| w.observe(x, y));
    // A failed write must not stop the game; the log is closed and the error is logged.
    if let Err(e) = log.write_frame(&state, dt_s, step) {
        tracing::warn!("drive log write failed, stopping: {e}");
        log.stop();
    }
}

/// Registers `drive.log`.
pub fn register(r: &mut ControlRegistry) {
    r.register("drive.log", log_command);
}

/// `drive.log`: with a `path` starts the log there; without one stops it.
fn log_command(world: &mut World, params: &Value) -> Outcome {
    let Some(path) = params.get("path").and_then(Value::as_str) else {
        world.resource_mut::<DriveLog>().stop();
        return Outcome::ok(json!({ "active": false }));
    };
    if path.is_empty() {
        return Outcome::err(RpcError::new(
            code::INVALID_PARAMS,
            "drive.log needs a file path (or no argument to stop)",
        ));
    }
    match world.resource_mut::<DriveLog>().start(PathBuf::from(path)) {
        Ok(()) => Outcome::ok(json!({ "active": true, "path": path })),
        Err(e) => Outcome::err(RpcError::new(
            code::INTERNAL_ERROR,
            format!("cannot create the drive log: {e}"),
        )),
    }
}
