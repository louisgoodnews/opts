//! Traffic-light programs and what they mean for vehicles.
//!
//! A junction object carries light programs: a repeating sequence of `[phase] <state> <seconds>`
//! (`docs/src/formats/text/sco.md`). The state numbers are those of OMSI's own signal-head script
//! (`Scripts/…/ampel1.osc`, "Traffic Light for Cars"): `0–2` red, `3–5` red + yellow, `6–8` green,
//! `9–11` yellow, anything else dark. A path names the light that governs it
//! (`[use_traffic_light]`, the next path only); the vehicle stops at the **start** of that path.
//! Which instant of the cycle is "now" is not documented: the cycle starts at midnight of the
//! session clock ❓ (all lights of the map then agree with each other, which is what matters).

/// Identifies a light program: the junction object's `id_code` and the program index
/// (`[use_traffic_light]`, numbered in declaration order across the object's groups).
pub type SignalKey = (u64, usize);

/// What a driver reads from a light.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aspect {
    /// Red, or red + yellow: stop.
    Stop,
    /// Green: go.
    Go,
    /// Yellow: stop if that is comfortably possible.
    Yellow,
    /// Dark: the light does not regulate (right of way applies).
    Off,
}

impl Aspect {
    /// The aspect of a phase state number.
    #[must_use]
    pub fn from_state(state: u32) -> Self {
        match state {
            0..=5 => Self::Stop,
            6..=8 => Self::Go,
            9..=11 => Self::Yellow,
            _ => Self::Off,
        }
    }
}

/// A repeating light program.
#[derive(Debug, Clone, PartialEq)]
pub struct SignalProgram {
    phases: Vec<(u32, f64)>,
    cycle: f64,
    /// How far before the stop line vehicles check the light (m); `0` = unspecified.
    pub approach: f64,
}

impl SignalProgram {
    /// Builds a program from `(state, seconds)` phases; `None` when the cycle is not positive.
    #[must_use]
    pub fn new(phases: Vec<(u32, f64)>, approach: f64) -> Option<Self> {
        let phases: Vec<_> = phases.into_iter().filter(|p| p.1 > 0.0).collect();
        let cycle: f64 = phases.iter().map(|p| p.1).sum();
        (cycle > 0.0).then_some(Self {
            phases,
            cycle,
            approach,
        })
    }

    /// Like [`new`](Self::new), but the program repeats every `period` seconds (the cycle time
    /// of its `[traffic_lights_group]`): the last phase's state is held until the period ends.
    /// Programs of one group thereby stay in step although their phase sums differ. A `period`
    /// shorter than the phases is ignored (nothing is cut off).
    #[must_use]
    pub fn in_period(phases: Vec<(u32, f64)>, period: f64, approach: f64) -> Option<Self> {
        let last = phases.last().map(|p| p.0);
        let mut p = Self::new(phases, approach)?;
        if let (Some(state), true) = (last, period > p.cycle) {
            // Held to the end of the period: the last *declared* phase (often `0` seconds,
            // meaning "the rest of the cycle").
            p.phases.push((state, period - p.cycle));
            p.cycle = period;
        }
        Some(p)
    }

    /// Length of one cycle in seconds.
    #[must_use]
    pub fn cycle(&self) -> f64 {
        self.cycle
    }

    /// The phase state at clock time `t` seconds.
    #[must_use]
    pub fn state_at(&self, t: f64) -> u32 {
        let mut x = t.rem_euclid(self.cycle);
        for &(state, dur) in &self.phases {
            if x < dur {
                return state;
            }
            x -= dur;
        }
        // Past the last phase (the program is shorter than its period): hold its final state.
        self.phases.last().map_or(12, |p| p.0)
    }

    /// The aspect at clock time `t`.
    #[must_use]
    pub fn aspect_at(&self, t: f64) -> Aspect {
        Aspect::from_state(self.state_at(t))
    }
}

#[cfg(test)]
#[path = "tests/unit.rs"]
mod tests;
