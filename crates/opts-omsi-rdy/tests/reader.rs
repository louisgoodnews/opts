//! Tests for the `.rdy` reader (OPTS-110). Fixtures are built here, in code: no OMSI content.
//!
//! The fixture follows the installed `.rdy` layout as far as the census showed it: an 8-byte
//! header (`84 19`, version `05` or `07`, flags `01` for 32-bit indices, a 4-byte stamp), then
//! the `.o3d` chunks: vertices (`0x17`), faces (`0x49`), materials (`0x26`).

use opts_omsi_rdy::{parse, RdyParseError};

/// Vertices in the fixture.
const VERTS: u32 = 3;

/// Builds a minimal one-triangle mesh with the given version byte (5 or 7).
fn fixture(version: u8) -> Vec<u8> {
    let mut b = vec![0x84, 0x19, version, 0x01, 0, 0, 0, 0];

    // Vertex chunk: tag, u32 count, then 32 bytes per vertex (position, normal, uv as f32).
    b.push(0x17);
    b.extend_from_slice(&VERTS.to_le_bytes());
    for i in 0..VERTS {
        let floats = [i as f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
        for f in floats {
            b.extend_from_slice(&f.to_le_bytes());
        }
    }

    // Face chunk: tag, u32 count, then per face three u32 indices and a u16 material index.
    b.push(0x49);
    b.extend_from_slice(&1u32.to_le_bytes());
    for i in [0u32, 1, 2] {
        b.extend_from_slice(&i.to_le_bytes());
    }
    b.extend_from_slice(&0u16.to_le_bytes());

    // Material chunk: tag, u16 count, then 44 fixed bytes and a length-prefixed name (empty here).
    b.push(0x26);
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&[0u8; 44]);
    b.push(0);
    b
}

#[test]
fn parses_v7_fixture() {
    let mesh = parse(&fixture(7)).expect("v7 fixture parses");
    assert_eq!(mesh.version, 7);
    assert_eq!(mesh.vertices.len(), VERTS as usize);
    assert_eq!(mesh.indices, vec![[0, 1, 2]]);
    assert_eq!(mesh.face_materials, vec![0]);
    assert_eq!(mesh.materials.len(), 1);
    assert!(mesh.transform.is_none());
}

#[test]
fn parses_v5_fixture() {
    let mesh = parse(&fixture(5)).expect("v5 fixture parses");
    assert_eq!(mesh.version, 5);
    assert_eq!(mesh.indices, vec![[0, 1, 2]]);
}

#[test]
fn every_truncated_prefix_is_an_error_and_does_not_panic() {
    let full = fixture(7);
    for len in 0..full.len() {
        assert!(
            parse(&full[..len]).is_err(),
            "prefix of {len} of {} bytes parsed",
            full.len()
        );
    }
}

#[test]
fn wrong_magic_is_an_error() {
    let mut bytes = fixture(7);
    bytes[0] = 0x00;
    assert_eq!(parse(&bytes), Err(RdyParseError::InvalidMagic(0x00, 0x19)));
}

#[test]
fn unsupported_version_is_an_error() {
    // Version 6 is in the installation (one file) but not in the `.o3d` reader's supported set.
    let bytes = fixture(6);
    assert_eq!(parse(&bytes), Err(RdyParseError::UnsupportedVersion(6)));
}

#[test]
fn single_byte_corruptions_do_not_panic() {
    let full = fixture(7);
    for i in 0..full.len() {
        for v in [0x00u8, 0xFF] {
            let mut bytes = full.clone();
            bytes[i] = v;
            let _ = parse(&bytes);
        }
    }
}
