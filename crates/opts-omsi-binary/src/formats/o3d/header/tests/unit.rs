//! Unit tests of `opts-omsi-binary/src/formats/o3d/header.rs`.

use super::*;

#[test]
fn test_valid_v1_header() {
    let bytes = [0x84, 0x19, 0x01, 0x17];
    let mut cursor = Cursor::new(&bytes[..]);
    let header = Header::parse(&mut cursor).expect("v1 header should parse");
    assert_eq!(header.version, 1);
    assert_eq!(header.flags, 0);
    assert_eq!(header.stamp, None);
    assert!(!header.is_32bit_indices());
    assert!(!header.is_32bit_counts());
    assert_eq!(cursor.position(), 3);
}

#[test]
fn test_valid_v3_header() {
    let bytes = [0x84, 0x19, 0x03, 0x01];
    let mut cursor = Cursor::new(&bytes[..]);
    let header = Header::parse(&mut cursor).expect("v3 header should parse");
    assert_eq!(header.version, 3);
    assert_eq!(header.flags, 1);
    assert_eq!(header.stamp, None);
    assert!(header.is_32bit_indices());
    assert!(header.is_32bit_counts());
    assert_eq!(cursor.position(), 4);
}

#[test]
fn test_valid_v7_header() {
    let bytes = [0x84, 0x19, 0x07, 0x02, 0x78, 0x56, 0x34, 0x12];
    let mut cursor = Cursor::new(&bytes[..]);
    let header = Header::parse(&mut cursor).expect("v7 header should parse");
    assert_eq!(header.version, 7);
    assert_eq!(header.flags, 2);
    assert_eq!(header.stamp, Some(0x1234_5678));
    assert!(!header.is_32bit_indices());
    assert!(header.is_32bit_counts());
    assert_eq!(cursor.position(), 8);
}

#[test]
fn test_truncated_header() {
    let bytes = [0x84, 0x19];
    let mut cursor = Cursor::new(&bytes[..]);
    let err = Header::parse(&mut cursor).unwrap_err();
    assert!(matches!(err, O3dParseError::Truncated { .. }));

    let v7_truncated = [0x84, 0x19, 0x07, 0x00, 0x01, 0x02];
    let mut cursor = Cursor::new(&v7_truncated[..]);
    let err = Header::parse(&mut cursor).unwrap_err();
    assert!(matches!(err, O3dParseError::Truncated { .. }));
}

#[test]
fn test_invalid_magic() {
    let bytes = [0x00, 0x00, 0x01];
    let mut cursor = Cursor::new(&bytes[..]);
    let err = Header::parse(&mut cursor).unwrap_err();
    assert_eq!(err, O3dParseError::InvalidMagic(0x00, 0x00));
}

#[test]
fn test_unsupported_version() {
    let bytes = [0x84, 0x19, 0x02];
    let mut cursor = Cursor::new(&bytes[..]);
    let err = Header::parse(&mut cursor).unwrap_err();
    assert_eq!(err, O3dParseError::UnsupportedVersion(2));

    let bytes_v8 = [0x84, 0x19, 0x08, 0x00];
    let mut cursor = Cursor::new(&bytes_v8[..]);
    let err = Header::parse(&mut cursor).unwrap_err();
    assert_eq!(err, O3dParseError::UnsupportedVersion(8));
}
