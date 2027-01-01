//! Native room and portal acoustic evaluation (`D-P23-4`).
//!
//! Evaluates vehicle interior isolation and door/window portals directly over [`Distance`] and
//! [`PortalReading`] with no external DSP graph dependency.

use crate::{
    db_to_gain, Distance, PortalReading, PORTAL_MAX_CUTOFF_HZ, PORTAL_MAX_GAIN_DB,
    PORTAL_MIN_CUTOFF_HZ, PORTAL_MIN_GAIN_DB,
};

/// Acoustic isolation settings for a vehicle interior or exterior room.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomAcoustics {
    /// Logical room name (`"exterior"`, `"cab"`, `"saloon"`, `"bellows"`).
    pub name: String,
    /// Low-pass cutoff frequency when sealed from outside (Hz).
    pub lowpass_hz: f32,
    /// Base room attenuation when sealed (dB).
    pub gain_db: f32,
}

impl RoomAcoustics {
    /// An unattenuated open-air exterior room.
    #[must_use]
    pub fn exterior() -> Self {
        Self {
            name: "exterior".to_owned(),
            lowpass_hz: PORTAL_MAX_CUTOFF_HZ,
            gain_db: PORTAL_MAX_GAIN_DB,
        }
    }

    /// Construct a clamped room profile.
    #[must_use]
    pub fn new(name: impl Into<String>, lowpass_hz: f32, gain_db: f32) -> Self {
        Self {
            name: name.into(),
            lowpass_hz: lowpass_hz.clamp(100.0, PORTAL_MAX_CUTOFF_HZ),
            gain_db: gain_db.clamp(-60.0, PORTAL_MAX_GAIN_DB),
        }
    }
}

/// Configurable low-pass and gain sweep for a movable acoustic portal (door/window).
#[derive(Debug, Clone, PartialEq)]
pub struct PortalCurve {
    /// Source animation channel driving openness (`0.0` closed .. `1.0` open).
    pub channel: String,
    /// Low-pass cutoff when closed (Hz).
    pub min_cutoff_hz: f32,
    /// Low-pass cutoff when open (Hz).
    pub max_cutoff_hz: f32,
    /// Gain attenuation when closed (dB).
    pub min_gain_db: f32,
    /// Gain attenuation when open (dB).
    pub max_gain_db: f32,
}

impl PortalCurve {
    /// Default door portal matching VBL's `900 Hz..18 kHz` and `-10..0 dB` sweep.
    #[must_use]
    pub fn standard(channel: impl Into<String>) -> Self {
        Self {
            channel: channel.into(),
            min_cutoff_hz: PORTAL_MIN_CUTOFF_HZ,
            max_cutoff_hz: PORTAL_MAX_CUTOFF_HZ,
            min_gain_db: PORTAL_MIN_GAIN_DB,
            max_gain_db: PORTAL_MAX_GAIN_DB,
        }
    }

    /// Evaluate the portal at normalized openness `open` (`0.0..=1.0`).
    #[must_use]
    pub fn evaluate(&self, open: f32) -> PortalReading {
        let t = open.clamp(0.0, 1.0);
        let cutoff = self.min_cutoff_hz + (self.max_cutoff_hz - self.min_cutoff_hz) * t;
        let gain_db = self.min_gain_db + (self.max_gain_db - self.min_gain_db) * t;
        PortalReading {
            cutoff_hz: cutoff.clamp(100.0, PORTAL_MAX_CUTOFF_HZ),
            gain_db: gain_db.clamp(-60.0, PORTAL_MAX_GAIN_DB),
        }
    }
}

/// Combined gain and low-pass filter state for one sound source.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AcousticFrame {
    /// Effective low-pass cutoff frequency (Hz).
    pub cutoff_hz: f32,
    /// Effective linear gain (`0.0..=1.0`).
    pub gain: f32,
}

/// Combine distance rolloff, listener room isolation, and an optional connecting portal.
#[must_use]
pub fn evaluate_source(
    distance: Distance,
    dist_m: f32,
    room: &RoomAcoustics,
    portal: Option<(&PortalCurve, f32)>,
) -> AcousticFrame {
    let base_gain = distance.gain(dist_m);
    let (cutoff_hz, isolation_db) = match portal {
        Some((curve, open)) => {
            let p = curve.evaluate(open);
            (
                room.lowpass_hz.max(p.cutoff_hz),
                room.gain_db.max(p.gain_db),
            )
        }
        None => (room.lowpass_hz, room.gain_db),
    };
    AcousticFrame {
        cutoff_hz,
        gain: (base_gain * db_to_gain(isolation_db)).clamp(0.0, 1.0),
    }
}

#[cfg(test)]
#[path = "acoustic/tests/unit.rs"]
mod tests;
