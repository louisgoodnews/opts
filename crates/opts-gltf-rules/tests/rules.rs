//! Rule tests for the OPTS glTF importer (OPTS-213). Written before the rules existed.

use opts_gltf_rules::{check_all, Budget, Expectation, Fault, MeshSummary};

/// A 2.0 m x 0.5 m bench, 0.45 m high, origin at ground contact in the centre of its footprint.
fn bench() -> MeshSummary {
    MeshSummary {
        min: [-1.0, 0.0, -0.25],
        max: [1.0, 0.45, 0.25],
        vertices: 24,
        triangles: 12,
    }
}

fn bench_expectation() -> Expectation {
    Expectation {
        footprint_m: Some([2.0, 0.5]),
        vertices: Some(24),
        triangles: Some(12),
        budget: Some(Budget {
            max_vertices: 100,
            max_triangles: 50,
        }),
    }
}

fn rule_names(faults: &[Fault]) -> Vec<&'static str> {
    faults.iter().map(|fault| fault.rule.name()).collect()
}

#[test]
fn good_bench_has_no_faults() {
    assert_eq!(
        check_all(&bench(), &bench_expectation()),
        Vec::<Fault>::new()
    );
}

#[test]
fn scale_fault_is_named_as_units_footprint() {
    let mut mesh = bench();
    mesh.min[0] *= 1000.0;
    mesh.max[0] *= 1000.0;
    mesh.min[2] *= 1000.0;
    mesh.max[2] *= 1000.0;
    let faults = check_all(&mesh, &bench_expectation());
    assert_eq!(rule_names(&faults), vec!["units.footprint"]);
}

#[test]
fn footprint_within_one_millimetre_passes() {
    let mut mesh = bench();
    mesh.max[0] += 0.0009;
    assert_eq!(check_all(&mesh, &bench_expectation()), Vec::<Fault>::new());
}

#[test]
fn pivot_two_millimetres_above_ground_is_named_as_pivot_ground() {
    let mut mesh = bench();
    mesh.min[1] = 0.002;
    mesh.max[1] = 0.452;
    let faults = check_all(&mesh, &bench_expectation());
    assert_eq!(rule_names(&faults), vec!["pivot.ground"]);
}

#[test]
fn vertex_and_triangle_counts_must_match_exactly() {
    let mut mesh = bench();
    mesh.triangles = 13;
    let faults = check_all(&mesh, &bench_expectation());
    assert_eq!(rule_names(&faults), vec!["counts.exact"]);
}

#[test]
fn triangle_budget_is_named_as_budget_triangles() {
    let mut mesh = bench();
    mesh.triangles = 60;
    let mut expect = bench_expectation();
    expect.triangles = None;
    let faults = check_all(&mesh, &expect);
    assert_eq!(rule_names(&faults), vec!["budget.triangles"]);
}

#[test]
fn inverted_bounds_are_named_as_bounds_valid() {
    let mut mesh = bench();
    mesh.max[1] = -0.5;
    let faults = check_all(&mesh, &Expectation::default());
    assert_eq!(rule_names(&faults), vec!["bounds.valid"]);
}

#[test]
fn empty_expectation_still_checks_the_pivot() {
    let mut mesh = bench();
    mesh.min[1] = 0.5;
    mesh.max[1] = 0.95;
    let faults = check_all(&mesh, &Expectation::default());
    assert_eq!(rule_names(&faults), vec!["pivot.ground"]);
}
