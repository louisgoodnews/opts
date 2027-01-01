//! OPTS glTF importer rules (OPTS-213, strategy S7 of the Blender toolkit).
//!
//! The rules are pure functions over a [`MeshSummary`]. The glTF reader only reads the JSON chunk
//! of a `.glb` from bytes the caller supplies; there is no Bevy, no OMSI data and no file access
//! in this crate.

mod budget;
mod check;
mod glb;
mod rules;
mod summary;

pub use budget::{check_budget, Budget};
pub use check::{check_all, Expectation};
pub use glb::{read_glb_summary, GlbError};
pub use rules::{
    check_bounds, check_count, check_footprint, check_pivot, Fault, Rule, TOLERANCE_M,
};
pub use summary::MeshSummary;
