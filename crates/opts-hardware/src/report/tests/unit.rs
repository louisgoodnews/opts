//! Unit tests of `opts-hardware/src/report.rs`.

use super::*;
use crate::fact::Fact;

#[test]
fn lines_cover_every_field_and_show_reasons() {
    let mut p = HardwareProfile::default();
    p.cpu.logical_cores = Fact::Known(8);
    p.cpu.features = Fact::Known(vec!["avx2".into(), "fma".into()]);
    let lines = fact_lines(&p);
    assert_eq!(lines.len(), crate::reference::FIELDS.len());
    let get = |k: &str| lines.iter().find(|(p, _)| p == k).map(|(_, v)| v.as_str());
    assert_eq!(get("cpu.logical_cores"), Some("8"));
    assert_eq!(get("cpu.features"), Some("avx2 fma"));
    assert_eq!(get("cpu.arch"), Some("unknown (not_probed)"));
    assert!(render_text(&p).contains("tile_radius"));
}
