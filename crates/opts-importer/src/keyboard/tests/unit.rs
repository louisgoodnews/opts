//! Parity of the keyboard copies with the parser's entries and modifier methods (S14).

use super::*;

const SAMPLE: &[u8] = b"\r\n[game]\r\n\r\n[entry]\r\nsim_pause\r\n25\r\n0\r\n\r\n[vehicles]\r\n\r\n[entry]\r\nhorn\r\n35\r\n1\r\n\r\n[entry]\r\nchange_give\r\n20\r\n4\r\n\r\n[entry]\r\nbroken\r\nx\r\n0\r\n";

#[test]
fn entries_and_sections_match_the_parser() {
    let p = parser::KeyboardConfig::parse(SAMPLE);
    let r = keyboard_config_from_bytes(SAMPLE);
    assert_eq!(r.bindings.len(), p.bindings.len());
    for (rec, par) in r.bindings.iter().zip(&p.bindings) {
        assert_eq!(rec.action, par.action);
        assert_eq!(rec.scan_code, par.scan_code);
        assert_eq!(rec.modifiers, par.modifiers);
        assert_eq!(rec.held, par.held());
        assert_eq!(rec.shift, par.shift());
        assert_eq!(rec.ctrl, par.ctrl());
        assert_eq!(rec.section, section_from_parsed(par.section));
    }
}

#[test]
fn vehicle_bindings_are_the_vehicle_section() {
    let r = keyboard_config_from_bytes(SAMPLE);
    let names: Vec<_> = r.vehicle_bindings().map(|b| b.action.as_str()).collect();
    assert_eq!(names, ["horn", "change_give"]);
    assert_eq!(r.bindings[0].section, KeySection::Game);
}

#[test]
fn modifier_flags_are_copied_from_the_parser_bits() {
    let r = keyboard_config_from_bytes(SAMPLE);
    let horn = &r.bindings[1];
    assert!(horn.held && !horn.shift && !horn.ctrl);
    let give = &r.bindings[2];
    assert!(!give.held && !give.shift && give.ctrl);
}
