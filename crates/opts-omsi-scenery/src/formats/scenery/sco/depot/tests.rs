//! Unit tests of the depot-place filter (`depot.rs`, decision 0031).

use super::super::SceneryObject;

/// One `[path]` line as the installed junction objects carry it (11 parameters).
const PATH_LINE: &str = "[path]\n10.0\n20.0\n0.5\n90.0\n-999.0\n35.0\n0.0\n0.0\n0\n3.5\n0\n";

#[test]
fn an_onlyeditor_depot_is_not_a_depot_place() {
    let sco = SceneryObject::parse(b"[onlyeditor]\n[mesh]\ndepot.x\n[depot]\n").expect("parse");
    assert!(!sco.is_depot_place("Dummy/BTH-Dummy.sco"));
}

#[test]
fn a_depot_with_a_path_and_a_crossing_group_is_not_a_depot_place() {
    let text = format!("[groups]\n1\nKreuzungen\n[depot]\n{PATH_LINE}");
    let sco = SceneryObject::from_text(&text).expect("parse");
    assert!(sco.depot && !sco.paths.is_empty());
    assert!(!sco.is_depot_place("Bus/Halle.sco"));
}

#[test]
fn a_depot_with_a_path_in_a_crossing_file_name_is_not_a_depot_place() {
    let text = format!("[depot]\n{PATH_LINE}");
    let sco = SceneryObject::from_text(&text).expect("parse");
    assert!(!sco.is_depot_place("Kreuzungen/Eishalle.sco"));
    assert!(!sco.is_depot_place("crossing/Eishalle.sco"));
}

#[test]
fn a_plain_depot_mesh_is_a_depot_place() {
    let sco = SceneryObject::from_text("[mesh]\ndepot.x\n[depot]\n").expect("parse");
    assert!(sco.is_depot_place("Bus/Bushalle.sco"));
}

#[test]
fn a_depot_with_a_path_but_no_crossing_words_is_a_depot_place() {
    // Spandau Bus Depot (`Zane/Omnibushof_S.sco`): it has a `[path]`, and it is kept.
    let text = format!("[groups]\n1\nZane\n[mesh]\nhof.x\n[depot]\n{PATH_LINE}");
    let sco = SceneryObject::from_text(&text).expect("parse");
    assert!(sco.is_depot_place("Zane/Omnibushof_S.sco"));
}

#[test]
fn an_onlyeditor_after_a_mesh_is_not_a_depot_place() {
    let sco = SceneryObject::from_text("[mesh]\ndepot.x\n[onlyeditor]\n[depot]\n").expect("parse");
    assert!(!sco.is_depot_place("Dummy/BTH-Dummy.sco"));
}

#[test]
fn a_crossing_word_in_a_sub_group_alone_does_not_make_a_crossing() {
    // Spryndorf Betriebshof: a depot filed under the sub-group `Crossings` of the top `Tarik` category.
    let text = format!("[groups]\n2\nTarik\nCrossings\n[mesh]\nhof.x\n[depot]\n{PATH_LINE}");
    let sco = SceneryObject::from_text(&text).expect("parse");
    assert!(sco.is_depot_place("Tarik/SZ Spryndorf/Spryndorf Betriebshof.sco"));
}
