//! Unit tests of `opts-omsi-text/src/formats/cti.rs`.

use super::*;

#[test]
fn items_group_by_name_and_setvars_follow_their_item() {
    let cti = CtiFile::parse(
        b"banner\n\n[item]\n Beige (AL)\nfarbschema_tex1\nEN92_1_AL.tga\n[item]\n Beige (AL)\nfarbschema_trans\ntr.tga\n[setvar]\nvis_wimpel_invisible\n1\n",
    );
    assert_eq!(cti.items.len(), 2);
    assert_eq!(cti.items[0].name, "Beige (AL)");
    assert_eq!(cti.items[1].slot, "farbschema_trans");
    assert_eq!(cti.setvars[0].repaint, "Beige (AL)");
    assert_eq!(cti.setvars[0].value, "1");
}

#[test]
fn setvar_before_any_item_is_ignored() {
    assert!(CtiFile::parse(b"[setvar]\nx\n1\n").setvars.is_empty());
}
