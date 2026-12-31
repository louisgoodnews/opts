//! The importer rules that compare one mesh with its expectation. Each returns the fault it found.

use crate::summary::MeshSummary;

/// Tolerance of the footprint and pivot rules, in metres (1 mm).
pub const TOLERANCE_M: f32 = 0.001;

/// A rule the importer can fail. [`Rule::name`] gives the name that reports print.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// The bounding box is inverted on some axis.
    Bounds,
    /// The footprint differs from the expected size: the scale or unit is wrong.
    Footprint,
    /// The lowest point is not on the ground plane.
    Pivot,
    /// A vertex or triangle count differs from the expected count.
    Counts,
    /// More vertices than the class budget allows.
    BudgetVertices,
    /// More triangles than the class budget allows.
    BudgetTriangles,
}

impl Rule {
    /// The stable name of the rule, as reports and tests print it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Bounds => "bounds.valid",
            Self::Footprint => "units.footprint",
            Self::Pivot => "pivot.ground",
            Self::Counts => "counts.exact",
            Self::BudgetVertices => "budget.vertices",
            Self::BudgetTriangles => "budget.triangles",
        }
    }
}

/// One failed rule with the values that failed it.
#[derive(Debug, Clone, PartialEq)]
pub struct Fault {
    /// The rule that failed.
    pub rule: Rule,
    /// What was measured and what was expected.
    pub message: String,
}

/// Builds a fault for `rule` with `message`.
pub(crate) fn fault(rule: Rule, message: String) -> Fault {
    Fault { rule, message }
}

/// The bounding box must not be inverted on any axis.
#[must_use]
pub fn check_bounds(mesh: &MeshSummary) -> Option<Fault> {
    let ordered = mesh
        .min
        .iter()
        .zip(mesh.max.iter())
        .all(|(lo, hi)| lo <= hi);
    (!ordered).then(|| fault(Rule::Bounds, "min is above max on an axis".to_string()))
}

/// The lowest point must sit on the ground plane (y = 0 within [`TOLERANCE_M`]).
#[must_use]
pub fn check_pivot(mesh: &MeshSummary) -> Option<Fault> {
    let lowest = mesh.min[1];
    (lowest.abs() > TOLERANCE_M).then(|| {
        fault(
            Rule::Pivot,
            format!("lowest y is {lowest:.4} m, expected 0 within 1 mm"),
        )
    })
}

/// The X and Z extent must match the expected footprint within [`TOLERANCE_M`].
#[must_use]
pub fn check_footprint(mesh: &MeshSummary, expected: [f32; 2]) -> Option<Fault> {
    let [x, z] = mesh.footprint();
    let off = (x - expected[0]).abs() > TOLERANCE_M || (z - expected[1]).abs() > TOLERANCE_M;
    off.then(|| {
        fault(
            Rule::Footprint,
            format!(
                "footprint is {x:.3} x {z:.3} m, expected {:.3} x {:.3} m",
                expected[0], expected[1]
            ),
        )
    })
}

/// A count must equal the expected count exactly. `what` names the count in the message.
#[must_use]
pub fn check_count(what: &str, actual: u32, expected: u32) -> Option<Fault> {
    (actual != expected).then(|| {
        fault(
            Rule::Counts,
            format!("{what} is {actual}, expected {expected}"),
        )
    })
}
