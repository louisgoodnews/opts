//! Unit tests of `opts-omsi-binary/src/formats/x/triangulate.rs`.

use super::*;

#[test]
fn test_triangulate_triangle() {
    let tris = triangulate_face(&[0, 1, 2], 3).expect("triangle should pass");
    assert_eq!(tris, vec![[0, 1, 2]]);
}

#[test]
fn test_triangulate_quad() {
    let tris = triangulate_face(&[0, 1, 2, 3], 4).expect("quad should pass");
    assert_eq!(tris, vec![[0, 1, 2], [0, 2, 3]]);
}

#[test]
fn test_ngon_is_fan_triangulated() {
    let tris = triangulate_face(&[0, 1, 2, 3, 4], 10).expect("pentagon");
    assert_eq!(tris, vec![[0, 1, 2], [0, 2, 3], [0, 3, 4]]);
}

#[test]
fn test_degenerate_faces_are_skipped() {
    assert!(triangulate_face(&[0, 1], 10).expect("line").is_empty());
    assert!(triangulate_face(&[], 10).expect("empty").is_empty());
}

#[test]
fn test_index_out_of_bounds() {
    let err = triangulate_face(&[0, 5, 2], 3).unwrap_err();
    assert_eq!(
        err,
        XParseError::IndexOutOfBounds {
            index: 5,
            vertex_count: 3,
        }
    );
}
