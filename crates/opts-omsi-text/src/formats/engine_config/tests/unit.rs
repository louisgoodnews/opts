//! Unit tests of `opts-omsi-text/src/formats/engine_config.rs`.

use super::*;

const SAMPLE: &[u8] = b"\r\n[game]\r\n\r\n[entry]\r\nsim_pause\r\n25\r\n0\r\n\r\n[vehicles]\r\n\r\n[entry]\r\nhorn\r\n35\r\n1\r\n\r\n[entry]\r\nchange_give\r\n20\r\n4\r\n\r\n[entry]\r\nbroken\r\nx\r\n0\r\n";

#[test]
fn entries_carry_their_section() {
    let cfg = KeyboardConfig::parse(SAMPLE);
    assert_eq!(cfg.bindings.len(), 3);
    assert_eq!(cfg.bindings[0].section, KeySection::Game);
    assert_eq!(cfg.bindings[0].action, "sim_pause");
    let vehicles: Vec<_> = cfg.vehicle_bindings().map(|b| b.action.as_str()).collect();
    assert_eq!(vehicles, ["horn", "change_give"]);
}

#[test]
fn modifier_bits() {
    let cfg = KeyboardConfig::parse(SAMPLE);
    let horn = &cfg.bindings[1];
    assert_eq!(horn.scan_code, 35);
    assert!(horn.held() && !horn.shift() && !horn.ctrl());
    let change = &cfg.bindings[2];
    assert!(change.ctrl() && !change.held() && !change.shift());
}

#[test]
fn entry_before_a_section_is_skipped() {
    assert!(KeyboardConfig::parse(b"[entry]\nhorn\n35\n1\n")
        .bindings
        .is_empty());
}
