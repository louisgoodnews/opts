//! The `config` group (OPTS-192): `opts-cli config show` prints the settings this client connects
//! with. It reads nothing but the client's settings, so it works with no control server running.
//! The token is reported only as set or not set; its value is never printed.

use serde_json::{json, Value};

use crate::client::ClientConfig;
use crate::exit;
use crate::output::{render_result, OutputMode};
use crate::protocol::PROTOCOL_VERSION;
use crate::run::out;

/// The settings as one JSON object: `host`, `port`, `timeout_ms`, `token` (`"set"` or `"not set"`)
/// and `protocol_version`.
#[must_use]
pub fn settings_info(config: &ClientConfig) -> Value {
    json!({
        "host": config.host,
        "port": config.port,
        "timeout_ms": config.timeout.as_millis() as u64,
        "token": if config.token.is_some() { "set" } else { "not set" },
        "protocol_version": PROTOCOL_VERSION,
    })
}

/// Runs `config` with the words after the group name. `show` (or no word) prints the settings;
/// any other word is a usage error. Returns the process exit code.
#[must_use]
pub fn run(mode: OutputMode, rest: &[String], config: &ClientConfig) -> u8 {
    match (rest.first().map(String::as_str), rest.len()) {
        (None | Some("show"), 0 | 1) => {
            if let Some(text) = render_result(mode, "config", &settings_info(config)) {
                out(&text);
            }
            exit::SUCCESS
        }
        (Some("show"), _) => {
            errln!("`config show` takes no arguments");
            exit::USAGE
        }
        (Some(other), _) => {
            errln!("unknown config command `{other}`; the only one is `config show`");
            exit::USAGE
        }
        (None, _) => exit::USAGE,
    }
}

#[cfg(test)]
#[path = "config/tests/unit.rs"]
mod tests;
