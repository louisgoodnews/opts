//! Unit tests `hardware_tests` of the parent module.

use super::*;

#[test]
fn hardware_section_only_when_the_context_carries_it() {
    let mut ctx = ReportContext::default();
    let plain = format_report(&ReportMeta::from_context(&ctx, "t".into(), None), "text");
    assert!(!plain.contains("Hardware profile"));
    ctx.hardware = Some("cpu.logical_cores  8\n".into());
    let with = format_report(&ReportMeta::from_context(&ctx, "t".into(), None), "text");
    assert!(with.contains("--- Hardware profile"));
    assert!(with.ends_with("cpu.logical_cores  8\n"));
    assert!(with.contains("text\n\n--- Hardware"));
}
