//! The jump watch: finds frames where the player vehicle moves further than a plausible step.
//!
//! A bus at 90 km/h covers about 0.4 m in a 60 Hz frame, so a step of a few metres in one frame
//! is a jump (OPTS-040 saw about 70 m in 0.3 s). The watch keeps the last position and reports the
//! step when it is over the threshold.

/// Remembers the last absolute position and reports the steps longer than `threshold_m`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JumpWatch {
    last: Option<(f64, f64)>,
    threshold_m: f64,
}

impl JumpWatch {
    /// A watch that reports steps longer than `threshold_m` metres.
    #[must_use]
    pub fn new(threshold_m: f64) -> Self {
        Self {
            last: None,
            threshold_m,
        }
    }

    /// Feeds the position of this frame. Returns the distance moved since the last frame when it
    /// is over the threshold, `None` otherwise (also for the first frame).
    pub fn observe(&mut self, x: f64, y: f64) -> Option<f64> {
        let step = self
            .last
            .map(|(px, py)| (x - px).hypot(y - py))
            .filter(|s| *s > self.threshold_m);
        self.last = Some((x, y));
        step
    }

    /// Forgets the last position, so the next frame is not measured against an old one.
    pub fn reset(&mut self) {
        self.last = None;
    }
}

#[cfg(test)]
#[path = "jump/tests/unit.rs"]
mod tests;
