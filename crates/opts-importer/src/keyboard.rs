//! Keyboard configuration (`Inputs/keyboard.cfg`), copied from the parser's `KeyboardConfig`
//! into the records of `opts-model`. The modifier flags are the parser's own methods, called on
//! each parsed binding (R3). The file is read by the caller; this module only parses and copies.

use opts_model::{KeyBindingRecord, KeySection, KeyboardConfigRecord};
use opts_omsi::formats::engine_config as parser;

/// Parses `keyboard.cfg` with the parser and copies the result. Unreadable entries are skipped
/// by the parser.
#[must_use]
pub fn keyboard_config_from_bytes(bytes: &[u8]) -> KeyboardConfigRecord {
    keyboard_config_from_parsed(&parser::KeyboardConfig::parse(bytes))
}

/// The record of a parsed configuration, copied field by field.
#[must_use]
pub fn keyboard_config_from_parsed(cfg: &parser::KeyboardConfig) -> KeyboardConfigRecord {
    KeyboardConfigRecord {
        bindings: cfg.bindings.iter().map(binding_from_parsed).collect(),
    }
}

/// The record of one parsed binding; the flags are the parser's methods.
#[must_use]
pub fn binding_from_parsed(b: &parser::KeyBinding) -> KeyBindingRecord {
    KeyBindingRecord {
        section: section_from_parsed(b.section),
        action: b.action.clone(),
        scan_code: b.scan_code,
        modifiers: b.modifiers,
        held: b.held(),
        shift: b.shift(),
        ctrl: b.ctrl(),
    }
}

fn section_from_parsed(s: parser::KeySection) -> KeySection {
    match s {
        parser::KeySection::Game => KeySection::Game,
        parser::KeySection::Vehicles => KeySection::Vehicles,
    }
}

#[cfg(test)]
#[path = "keyboard/tests/unit.rs"]
mod tests;
