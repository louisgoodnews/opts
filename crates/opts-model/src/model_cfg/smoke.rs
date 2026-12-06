//! Smoke emitters of a vehicle model (`[smoke]`).

/// A particle emitter (`[smoke]`): exhaust, tyre spray or coolant puffs.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeRecord {
    /// Emitter position in vehicle space.
    pub pos: [f32; 3],
    /// Emission direction.
    pub dir: [f32; 3],
    /// Variable gating the emitter, when named.
    pub variable: Option<String>,
    /// Variable driving the emission frequency, when named.
    pub freq_variable: Option<String>,
}
