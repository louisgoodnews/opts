//! Portal low-pass cutoff and room-isolation attenuation curves (M-0205, VBL `PortalReading`).

use crate::db_to_gain;

/// Minimum low-pass cutoff frequency (Hz) for a closed portal.
pub const PORTAL_MIN_CUTOFF_HZ: f32 = 900.0;
/// Maximum low-pass cutoff frequency (Hz) for an open portal.
pub const PORTAL_MAX_CUTOFF_HZ: f32 = 18_000.0;
/// Minimum gain attenuation (dB) for a closed portal.
pub const PORTAL_MIN_GAIN_DB: f32 = -10.0;
/// Maximum gain attenuation (dB) for an open portal.
pub const PORTAL_MAX_GAIN_DB: f32 = 0.0;

/// Interior/exterior portal acoustic reading matching VBL's `PortalReading` contract.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PortalReading {
    /// Low-pass filter cutoff frequency in Hz (`900.0..=18_000.0`).
    pub cutoff_hz: f32,
    /// Room isolation gain adjustment in dB (`-10.0..=0.0`).
    pub gain_db: f32,
}

impl PortalReading {
    /// Creates a clamped [`PortalReading`].
    #[must_use]
    pub fn new(cutoff_hz: f32, gain_db: f32) -> Self {
        Self {
            cutoff_hz: cutoff_hz.clamp(PORTAL_MIN_CUTOFF_HZ, PORTAL_MAX_CUTOFF_HZ),
            gain_db: gain_db.clamp(PORTAL_MIN_GAIN_DB, PORTAL_MAX_GAIN_DB),
        }
    }

    /// A fully closed portal (strongest low-pass muffling and attenuation).
    #[must_use]
    pub const fn closed() -> Self {
        Self {
            cutoff_hz: PORTAL_MIN_CUTOFF_HZ,
            gain_db: PORTAL_MIN_GAIN_DB,
        }
    }

    /// A fully open portal (no additional muffling or attenuation).
    #[must_use]
    pub const fn open() -> Self {
        Self {
            cutoff_hz: PORTAL_MAX_CUTOFF_HZ,
            gain_db: PORTAL_MAX_GAIN_DB,
        }
    }

    /// Linearly interpolates between [`Self::closed`] (`0.0`) and [`Self::open`] (`1.0`).
    #[must_use]
    pub fn interpolate(openness: f32) -> Self {
        let t = openness.clamp(0.0, 1.0);
        Self::new(
            PORTAL_MIN_CUTOFF_HZ + (PORTAL_MAX_CUTOFF_HZ - PORTAL_MIN_CUTOFF_HZ) * t,
            PORTAL_MIN_GAIN_DB + (PORTAL_MAX_GAIN_DB - PORTAL_MIN_GAIN_DB) * t,
        )
    }

    /// Converts [`Self::gain_db`] into a linear gain multiplier.
    #[must_use]
    pub fn linear_gain(&self) -> f32 {
        db_to_gain(self.gain_db)
    }
}

impl Default for PortalReading {
    fn default() -> Self {
        Self::open()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_bounds_and_interpolates_openness() {
        let clamped = PortalReading::new(100.0, 5.0);
        assert_eq!(clamped.cutoff_hz, PORTAL_MIN_CUTOFF_HZ);
        assert_eq!(clamped.gain_db, PORTAL_MAX_GAIN_DB);

        assert_eq!(PortalReading::interpolate(0.0), PortalReading::closed());
        assert_eq!(PortalReading::interpolate(1.0), PortalReading::open());
        let mid = PortalReading::interpolate(0.5);
        assert!((mid.cutoff_hz - 9_450.0).abs() < 1e-3);
        assert!((mid.gain_db + 5.0).abs() < 1e-3);
        assert!(
            mid.linear_gain() < 1.0 && mid.linear_gain() > PortalReading::closed().linear_gain()
        );
    }
}
