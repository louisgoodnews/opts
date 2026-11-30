//! Force feedback (M-0102): the scripts' `FF_Vib_*` values reach a device, clamped, and only
//! when they change.

use std::sync::{Arc, Mutex};

use opts_bevy::VehicleScripts;
use opts_game::force_feedback::{
    vibration_of, ForceFeedback, ForceFeedbackDevice, NoForceFeedback, Vibration, MAX_AMPLITUDE,
};
use opts_sim::script::ScriptEngine;

/// A device that records every call.
#[derive(Clone, Default)]
struct Recorder(Arc<Mutex<Vec<(f32, f32)>>>);

impl ForceFeedbackDevice for Recorder {
    fn set_vibration(&mut self, amplitude: f32, period: f32) {
        self.0.lock().unwrap().push((amplitude, period));
    }
}

fn scripts_with(amp: Option<f32>, period: Option<f32>) -> VehicleScripts {
    let (mut engine, _) = ScriptEngine::from_sources(&[("t.osc", "{frame}\n{end}")]);
    if let Some(a) = amp {
        engine.set("FF_Vib_Amp", a);
    }
    if let Some(p) = period {
        engine.set("FF_Vib_Period", p);
    }
    VehicleScripts::new(engine)
}

#[test]
fn a_vehicle_without_the_variables_reads_no_vibration() {
    assert_eq!(
        vibration_of(&scripts_with(None, None)),
        Vibration::default()
    );
}

#[test]
fn the_script_values_are_read_case_insensitively() {
    let v = vibration_of(&scripts_with(Some(0.4), Some(250.0)));
    assert_eq!(
        v,
        Vibration {
            amplitude: 0.4,
            period: 250.0
        }
    );
}

#[test]
fn amplitude_is_clamped_and_nan_reads_as_zero() {
    let high = Vibration::clamped(7.0, -3.0);
    assert_eq!(high.amplitude, MAX_AMPLITUDE);
    assert_eq!(high.period, 0.0);
    let nan = Vibration::clamped(f32::NAN, f32::NAN);
    assert_eq!(nan, Vibration::default());
}

#[test]
fn the_device_is_called_only_when_the_pair_changes() {
    let rec = Recorder::default();
    let mut ff = ForceFeedback::new(rec.clone());
    let a = Vibration {
        amplitude: 0.5,
        period: 100.0,
    };
    ff.offer(a);
    ff.offer(a);
    ff.offer(Vibration {
        amplitude: 0.0,
        period: 100.0,
    });
    assert_eq!(ff.sent, 2);
    assert_eq!(*rec.0.lock().unwrap(), vec![(0.5, 100.0), (0.0, 100.0)]);
}

#[test]
fn the_default_device_accepts_any_pair() {
    let mut ff = ForceFeedback::default();
    ff.offer(Vibration {
        amplitude: 1.0,
        period: 1.0,
    });
    assert_eq!(ff.sent, 1);
    let _ = NoForceFeedback;
}
