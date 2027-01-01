//! Unit tests of `opts-game/src/help/credits.rs`.

use super::*;
use crate::help::HelpTab;

#[test]
fn every_third_party_component_has_one_line_with_its_licence() {
    let lines = component_lines();
    assert_eq!(lines.len(), COMPONENTS.len());
    for ((name, licence), line) in COMPONENTS.iter().zip(&lines) {
        assert!(line.starts_with(name), "{line}");
        assert!(line.ends_with(licence), "{line}");
    }
}

#[test]
fn the_credits_tab_is_last_and_reachable_by_its_id() {
    assert_eq!(HelpTab::ALL.last(), Some(&HelpTab::Credits));
    assert_eq!(HelpTab::parse("credits"), Some(HelpTab::Credits));
}
