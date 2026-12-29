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

/// Parsed top-level `vehicle <Name> { ... }` document.
#[derive(Debug, Clone, PartialEq)]
pub struct VehicleDoc {
    /// Vehicle type identifier declared after `vehicle`.
    pub name: String,
    /// Physical parameters declared inside `params { ... }`.
    pub params: Vec<ParamDecl>,
    /// Source span of the `vehicle` header.
    pub span: VblSpan,
}
