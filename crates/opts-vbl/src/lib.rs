//! Pure-Rust Vehicle Behaviour Language (VBL) front-end (`D-P23-2`).
//!
//! Parses `.vbl` vehicle scripts directly, lowers them into `opts-script-lang` source, runs
//! static checks, and compiles to bytecode [`Program`] without any Python dependency.

pub mod acoustics;
pub mod ast;
pub mod lower;
pub mod parser;

use opts_audio_curves::{PortalCurve, RoomAcoustics};
use opts_script_lang::vbl::VblDiagnostic;
use opts_script_lang::{compile, parse, Program};
use thiserror::Error;

pub use acoustics::validate_acoustics;
pub use ast::{ParamDecl, PortalDecl, RoomDecl, VblSpan, VehicleDoc};
pub use lower::{lower_acoustics, lower_to_opts_script};
pub use parser::parse_vbl;

/// Compiled result of a `.vbl` source file.
pub struct CompiledVbl {
    /// Parsed VBL document AST.
    pub doc: VehicleDoc,
    /// Lowered `opts-script-lang` source (for editor inspection and debugging).
    pub opts_script: String,
    /// Compiled `opts-script-lang` bytecode program ready for `Runtime`.
    pub program: Program,
    /// Lowered native room acoustic profiles (`D-P23-4`).
    pub rooms: Vec<RoomAcoustics>,
    /// Lowered native portal attenuation/low-pass curves (`D-P23-4`).
    pub portals: Vec<PortalCurve>,
}

/// Errors produced while compiling `.vbl` to `opts-script-lang` bytecode.
#[derive(Debug, Error)]
pub enum VblError {
    /// VBL parse error with source spans.
    #[error("VBL parse failed with {} diagnostic(s)", .0.len())]
    Parse(Vec<VblDiagnostic>),
    /// Lowered `opts-script-lang` failed parsing, static checking, or compilation.
    #[error("VBL lowering failed with {0} diagnostic(s)")]
    Check(usize),
}

/// Parse, lower, type-check, and compile a `.vbl` file directly to bytecode.
pub fn compile_vbl(path: &str, src: &str) -> Result<CompiledVbl, VblError> {
    let doc = parse_vbl(path, src).map_err(VblError::Parse)?;
    validate_acoustics(path, &doc).map_err(VblError::Parse)?;
    let opts_script = lower_to_opts_script(&doc);
    let script = parse(path, &opts_script).map_err(|diags| VblError::Check(diags.len()))?;
    let _checked =
        opts_script_lang::check(path, &script).map_err(|diags| VblError::Check(diags.len()))?;
    let program = compile(path, &script).map_err(|diags| VblError::Check(diags.len()))?;
    let (rooms, portals) = lower_acoustics(&doc);
    Ok(CompiledVbl {
        doc,
        opts_script,
        program,
        rooms,
        portals,
    })
}
