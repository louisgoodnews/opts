//! The expectation for one mesh, and the entry point that runs every rule it switches on.

use crate::budget::{check_budget, Budget};
use crate::rules::{check_bounds, check_count, check_footprint, check_pivot, Fault};
use crate::summary::MeshSummary;

/// What the expectation file says about one mesh. `None` switches a rule off.
/// The bounds and pivot rules always run.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Expectation {
    /// Expected X and Z extent in metres.
    pub footprint_m: Option<[f32; 2]>,
    /// Expected vertex count.
    pub vertices: Option<u32>,
    /// Expected triangle count.
    pub triangles: Option<u32>,
    /// Class budget.
    pub budget: Option<Budget>,
}

/// Runs every rule the expectation switches on and returns all faults, in rule order.
#[must_use]
pub fn check_all(mesh: &MeshSummary, expect: &Expectation) -> Vec<Fault> {
    let mut faults: Vec<Fault> = Vec::new();
    faults.extend(check_bounds(mesh));
    faults.extend(check_pivot(mesh));
    if let Some(expected) = expect.footprint_m {
        faults.extend(check_footprint(mesh, expected));
    }
    if let Some(expected) = expect.vertices {
        faults.extend(check_count("vertices", mesh.vertices, expected));
    }
    if let Some(expected) = expect.triangles {
        faults.extend(check_count("triangles", mesh.triangles, expected));
    }
    if let Some(budget) = expect.budget {
        faults.extend(check_budget(mesh, budget));
    }
    faults
}
