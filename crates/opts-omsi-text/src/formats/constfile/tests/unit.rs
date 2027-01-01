//! Unit tests of `opts-omsi-text/src/formats/constfile.rs`.

use super::*;

#[test]
fn t_cst_001_to_003_scalars_comments_and_curves() {
    let f = ConstFile::parse(
        b"Abblendlicht: 35W\r\n[const]\r\nfoo\r\n0.35\r\n.....\r\n[newcurve]\r\nretarder\r\n[pnt]\r\n0\r\n0\r\n[pnt]\r\n10\r\n194\r\n[pnt]\r\n20\r\n388\r\n",
    );
    assert_eq!(f.scalars, [("foo".to_owned(), 0.35)]);
    assert_eq!(
        f.curves[0].points,
        [(0.0, 0.0), (10.0, 194.0), (20.0, 388.0)]
    );
    assert!(f.warnings.is_empty());
}

#[test]
fn t_cst_005_and_006_duplicates_and_truncation_warn() {
    let f = ConstFile::parse(b"[const]\na\n1\n[const]\na\n2\n[newcurve]\nc\n[pnt]\n5\n");
    assert_eq!(f.scalars.len(), 2);
    assert!(f.warnings.iter().any(|w| w.contains("duplicate")));
    assert!(f.warnings.iter().any(|w| w.contains("truncated")));
    assert!(f.curves[0].points.is_empty());
}

#[test]
fn missing_value_and_stray_pnt_are_skipped() {
    let f = ConstFile::parse(b"[pnt]\n1\n2\n[const]\nname\nabc\n");
    assert!(f.scalars.is_empty());
    assert_eq!(f.warnings.len(), 2);
}
