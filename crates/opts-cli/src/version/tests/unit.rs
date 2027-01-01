//! Unit tests of `opts-cli/src/version.rs`.

use super::*;

#[test]
fn the_info_names_the_three_versions() {
    let info = version_info();
    assert_eq!(info["opts_cli"], env!("CARGO_PKG_VERSION"));
    assert_eq!(info["protocol_version"], PROTOCOL_VERSION);
    assert!(info["rust_version"].as_str().is_some_and(|v| !v.is_empty()));
}
