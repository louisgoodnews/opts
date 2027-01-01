//! Unit tests of `opts-omsi-text/src/formats/varlist.rs`.

use super::*;

#[test]
fn blank_lines_are_skipped_and_names_trimmed() {
    let v = VarList::parse(b"lights_sw_blinker\r\n\r\n  lights_rueck \r\n");
    assert_eq!(v.names, ["lights_sw_blinker", "lights_rueck"]);
}
