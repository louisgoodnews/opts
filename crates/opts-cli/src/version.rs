//! The `version` command: the versions this binary was built with. It reads nothing but its own
//! compile-time constants, so it works with no control server running.

use serde_json::{json, Value};

use crate::exit;
use crate::output::{render_result, OutputMode};
use crate::protocol::PROTOCOL_VERSION;
use crate::run::out;

/// The versions as one JSON object: `opts_cli` (this crate), `protocol_version` (the control
/// protocol this client speaks) and `rust_version` (the workspace `rust-version`, the MSRV).
#[must_use]
pub fn version_info() -> Value {
    json!({
        "opts_cli": env!("CARGO_PKG_VERSION"),
        "protocol_version": PROTOCOL_VERSION,
        "rust_version": env!("CARGO_PKG_RUST_VERSION"),
    })
}

/// Prints the versions in the chosen output mode; always returns [`exit::SUCCESS`].
#[must_use]
pub fn show(mode: OutputMode) -> u8 {
    if let Some(text) = render_result(mode, "version", &version_info()) {
        out(&text);
    }
    exit::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_info_names_the_three_versions() {
        let info = version_info();
        assert_eq!(info["opts_cli"], env!("CARGO_PKG_VERSION"));
        assert_eq!(info["protocol_version"], PROTOCOL_VERSION);
        assert!(info["rust_version"].as_str().is_some_and(|v| !v.is_empty()));
    }
}
