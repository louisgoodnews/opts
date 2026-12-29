//! Abstract syntax tree for the pure-Rust VBL front-end.

/// One-based source location in a `.vbl` file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VblSpan {
    /// 1-based line number.
    pub line: usize,
    /// 1-based column number.
    pub column: usize,
}

/// A parsed `params` entry with numeric value and optional SI/transit unit.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamDecl {
    /// Parameter name (for example `"mass"`, `"power"`, `"regen"`).
    pub name: String,
    /// Numeric value expressed in the declared unit.
    pub value: f64,
    /// Optional unit symbol (`"kg"`, `"kW"`, `"bar"`, `"m/s"`, ...).
    pub unit: Option<String>,
    /// Source span of the declaration.
    pub span: VblSpan,
}

/// Declarative acoustic room entry inside `acoustics { ... }`.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomDecl {
    /// Logical room name (for example `"cab"`, `"saloon"`, `"bellows"`, `"exterior"`).
    pub name: String,
    /// Optional low-pass cutoff in Hz when sealed.
    pub lowpass_hz: Option<f32>,
    /// Optional attenuation in dB when sealed.
    pub gain_db: Option<f32>,
    /// Source span of the declaration.
    pub span: VblSpan,
}

/// Declarative acoustic portal connecting two rooms via an animation channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortalDecl {
    /// Animation channel driving openness (`0.0..=1.0`, for example `"door_1.open"`).
    pub channel: String,
    /// First room connected by the portal.
    pub from_room: String,
    /// Second room connected by the portal.
    pub to_room: String,
    /// Source span of the declaration.
    pub span: VblSpan,
}

/// Parsed top-level `vehicle <Name> { ... }` document.
#[derive(Debug, Clone, PartialEq)]
pub struct VehicleDoc {
    /// Vehicle type identifier declared after `vehicle`.
    pub name: String,
    /// Physical parameters declared inside `params { ... }`.
    pub params: Vec<ParamDecl>,
    /// Declarative acoustic rooms inside `acoustics { ... }`.
    pub rooms: Vec<RoomDecl>,
    /// Declarative acoustic portals inside `acoustics { ... }`.
    pub portals: Vec<PortalDecl>,
    /// Source span of the `vehicle` header.
    pub span: VblSpan,
}
