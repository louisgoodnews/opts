//! Unit tests of `opts-omsi-binary/src/formats/x/header.rs`.

use super::*;

#[test]
fn test_valid_header_0303_txt_0032() {
    let raw = b"xof 0303txt 0032\r\nFrame Root { }";
    let (header, remainder) = parse_header(raw).expect("header should parse");
    assert_eq!(
        header,
        XHeader {
            version: (3, 3),
            float_bits: 32,
            binary: false,
        }
    );
    assert_eq!(remainder, b"\r\nFrame Root { }");
}

#[test]
fn test_valid_header_0302_txt_0064() {
    let raw = b"xof 0302txt 0064payload";
    let (header, remainder) = parse_header(raw).expect("header should parse");
    assert_eq!(
        header,
        XHeader {
            version: (3, 2),
            float_bits: 64,
            binary: false,
        }
    );
    assert_eq!(remainder, b"payload");
}

#[test]
fn test_invalid_magic() {
    let raw = b"xoff0303txt 0032";
    let err = parse_header(raw).unwrap_err();
    assert_eq!(err, XParseError::InvalidMagic(*b"xoff"));
}

#[test]
fn test_truncated_header() {
    let raw = b"xof 0303";
    let err = parse_header(raw).unwrap_err();
    assert_eq!(err, XParseError::TruncatedHeader(8));
}

#[test]
fn test_accepts_binary_format_and_rejects_compressed() {
    let (header, _) = parse_header(b"xof 0303bin 0032").expect("binary header");
    assert!(header.binary);
    let err = parse_header(b"xof 0303tzip0032").unwrap_err();
    assert_eq!(err, XParseError::UnsupportedFormat("tzip".to_string()));
}

#[test]
fn test_unsupported_version() {
    let raw = b"xof 0304txt 0032";
    let err = parse_header(raw).unwrap_err();
    assert_eq!(err, XParseError::UnsupportedVersion("0304".to_string()));
}
