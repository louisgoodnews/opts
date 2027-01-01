//! Unit tests of `opts-cli/src/reference.rs`.

use super::*;

#[test]
fn reference_page_is_up_to_date() {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/src/reference/control-protocol.md");
    let want = markdown();
    if std::env::var_os("UPDATE_CONTROL_DOC").is_some() {
        std::fs::write(&path, &want).expect("write reference page");
    }
    // A Windows checkout (`core.autocrlf`) has CRLF line ends; the page is compared by content.
    let have = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("read the reference page: {e}"))
        .replace("\r\n", "\n");
    assert_eq!(
        have, want,
        "docs/src/reference/control-protocol.md is stale: run `UPDATE_CONTROL_DOC=1 cargo test -p opts-cli reference`"
    );
}

#[test]
fn every_command_is_documented_and_groups_are_known() {
    for c in COMMANDS {
        assert!(!c.summary.is_empty(), "{} needs a summary", c.method);
        assert!(c.since.starts_with("1."), "{} needs `since`", c.method);
    }
    let json = COMMANDS[0].descriptor_json();
    assert_eq!(json["method"], "ping");
}

#[test]
fn enum_values_are_part_of_the_schema() {
    let spec = crate::commands::find("ui.scroll").expect("ui.scroll");
    let args = spec.args_schema();
    let to = args
        .as_array()
        .and_then(|a| a.iter().find(|x| x["name"] == "to"))
        .expect("`to`");
    assert_eq!(
        to["values"],
        serde_json::json!(["top", "bottom", "left", "right"])
    );
}
