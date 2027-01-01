//! Fixture test (OPTS-213): a good bench and a scale-fault bench are written to `CARGO_TARGET_TMPDIR`,
//! read back through the glTF reader, and checked by the importer rules.

use std::fs;
use std::path::PathBuf;

use opts_gltf_rules::{check_all, read_glb_summary, Budget, Expectation};

/// A JSON-only `.glb` holding one box mesh: 24 vertices, 36 indices (12 triangles).
fn box_glb(min: [f64; 3], max: [f64; 3]) -> Vec<u8> {
    let json = serde_json::json!({
        "asset": { "version": "2.0" },
        "meshes": [{ "primitives": [{
            "attributes": { "POSITION": 0 },
            "indices": 1
        }] }],
        "accessors": [
            { "componentType": 5126, "count": 24, "type": "VEC3", "min": min, "max": max },
            { "componentType": 5123, "count": 36, "type": "SCALAR" }
        ]
    })
    .to_string();
    let mut json_bytes = json.into_bytes();
    while !json_bytes.len().is_multiple_of(4) {
        json_bytes.push(b' ');
    }
    let total = 12 + 8 + json_bytes.len();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x4E4F_534Au32.to_le_bytes());
    out.extend_from_slice(&json_bytes);
    out
}

fn write_fixture(name: &str, bytes: &[u8]) -> PathBuf {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("scratch dir");
    let path = dir.keep().join(name);
    fs::write(&path, bytes).expect("write fixture");
    path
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

#[test]
fn good_fixture_is_accepted() {
    let bytes = box_glb([-1.0, 0.0, -0.25], [1.0, 0.45, 0.25]);
    let path = write_fixture("good-bench.glb", &bytes);
    let mesh = read_glb_summary(&fs::read(&path).expect("read fixture")).expect("glb header");
    assert_eq!((mesh.vertices, mesh.triangles), (24, 12));
    assert_eq!(check_all(&mesh, &bench_expectation()), Vec::new());
}

#[test]
fn scale_fault_fixture_is_rejected_by_units_footprint() {
    // A 2 m door written at 2,000 units: the footprint is 1000 times too large.
    let bytes = box_glb([-1000.0, 0.0, -250.0], [1000.0, 450.0, 250.0]);
    let path = write_fixture("scale-fault-bench.glb", &bytes);
    let mesh = read_glb_summary(&fs::read(&path).expect("read fixture")).expect("glb header");
    let faults = check_all(&mesh, &bench_expectation());
    let names: Vec<&str> = faults.iter().map(|fault| fault.rule.name()).collect();
    assert_eq!(names, vec!["units.footprint"]);
}

#[test]
fn bytes_without_glb_magic_are_rejected() {
    let path = write_fixture("not-a-glb.glb", b"this is not a glTF file at all");
    let bytes = fs::read(&path).expect("read fixture");
    assert!(read_glb_summary(&bytes).is_err());
}
