//! The jump watch: finds frames where the player vehicle moves further than a plausible step.
//!
//! A bus at 90 km/h covers about 0.4 m in a 60 Hz frame, so a step of a few metres in one frame
//! is a jump (ISS-040 saw about 70 m in 0.3 s). The watch keeps the last position and reports the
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
mod tests {
    use super::JumpWatch;

    #[test]
    fn the_first_frame_is_never_a_jump() {
        let mut w = JumpWatch::new(2.0);
        assert_eq!(w.observe(1.0e6, -2.0e6), None);
    }

    #[test]
    fn a_normal_step_is_not_reported() {
        let mut w = JumpWatch::new(2.0);
        w.observe(0.0, 0.0);
        assert_eq!(w.observe(0.4, 0.0), None);
    }

    #[test]
    fn a_seventy_metre_step_is_reported_with_its_length() {
        let mut w = JumpWatch::new(2.0);
        w.observe(0.0, 0.0);
        let step = w.observe(70.0, 0.0).expect("a jump");
        assert!((step - 70.0).abs() < 1e-9, "{step}");
    }

    #[test]
    fn reset_forgets_the_last_position() {
        let mut w = JumpWatch::new(2.0);
        w.observe(0.0, 0.0);
        w.reset();
        assert_eq!(w.observe(500.0, 0.0), None);
    }
}
