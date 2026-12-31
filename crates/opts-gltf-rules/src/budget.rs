//! The vertex and triangle budget of one object class.

use crate::rules::{fault, Fault, Rule};
use crate::summary::MeshSummary;

/// Ceilings for one object class. The values come from the project's spec, not from this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    /// Most vertices the mesh may have.
    pub max_vertices: u32,
    /// Most triangles the mesh may have.
    pub max_triangles: u32,
}

/// Reports each count that is above its ceiling.
#[must_use]
pub fn check_budget(mesh: &MeshSummary, budget: Budget) -> Vec<Fault> {
    let vertices = (mesh.vertices > budget.max_vertices).then(|| {
        fault(
            Rule::BudgetVertices,
            format!("{} vertices, budget {}", mesh.vertices, budget.max_vertices),
        )
    });
    let triangles = (mesh.triangles > budget.max_triangles).then(|| {
        fault(
            Rule::BudgetTriangles,
            format!(
                "{} triangles, budget {}",
                mesh.triangles, budget.max_triangles
            ),
        )
    });
    vertices.into_iter().chain(triangles).collect()
}
