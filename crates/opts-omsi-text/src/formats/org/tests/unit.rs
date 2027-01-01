//! Unit tests of `opts-omsi-text/src/formats/org/mod.rs`.

use super::*;

#[test]
fn test_parse_basic_pool() {
    let sample = "B-KL 7093\r\nB-PU 8018\nB-KH 3463\r\n";
    let pool = parse_org(sample).unwrap();
    assert_eq!(pool.total_count(), 3);
    assert_eq!(pool.unique_count(), 3);
    assert_eq!(pool.select_by_index(0), Some("B-KL 7093"));
    assert_eq!(pool.select_by_index(1), Some("B-PU 8018"));
    assert_eq!(pool.select_by_index(2), Some("B-KH 3463"));
    assert_eq!(pool.select_by_index(3), None);
}

#[test]
fn test_parse_weighted_pool() {
    let sample = "A\nA\nA\nB\n";
    let pool = parse_org(sample).unwrap();
    assert_eq!(pool.total_count(), 4);
    assert_eq!(pool.unique_count(), 2);
    assert_eq!(pool.weight("A"), 3);
    assert_eq!(pool.weight("B"), 1);
    assert_eq!(pool.weight("C"), 0);
}

#[test]
fn test_empty_pool_rejected() {
    let empty = "   \r\n\n  \t  \r\n";
    assert_eq!(parse_org(empty), Err(OrgParseError::EmptyPool));
}

#[test]
fn test_parse_cp1252_bytes() {
    // "München" in CP1252: 'ü' is 0xFC
    let cp1252_bytes = vec![0x4D, 0xFC, 0x6E, 0x63, 0x68, 0x65, 0x6E, 0x0A];
    let pool = RegistrationPool::parse_bytes(&cp1252_bytes).unwrap();
    assert_eq!(pool.select_by_index(0), Some("München"));
}
