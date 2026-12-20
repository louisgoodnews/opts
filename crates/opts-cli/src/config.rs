//! The `config` group (ISS-192): `opts-cli config show` prints the settings this client connects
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
mod tests {
    use super::*;
    use std::time::Duration;

    fn config(token: Option<&str>) -> ClientConfig {
        ClientConfig {
            host: "127.0.0.1".into(),
            port: 44201,
            token: token.map(str::to_owned),
            timeout: Duration::from_millis(2500),
        }
    }

    #[test]
    fn the_settings_name_host_port_timeout_and_protocol() {
        let info = settings_info(&config(None));
        assert_eq!(info["host"], "127.0.0.1");
        assert_eq!(info["port"], 44201);
        assert_eq!(info["timeout_ms"], 2500);
        assert_eq!(info["protocol_version"], PROTOCOL_VERSION);
    }

    #[test]
    fn the_token_is_reported_as_set_and_its_value_is_never_shown() {
        let info = settings_info(&config(Some("s3cret-value")));
        assert_eq!(info["token"], "set");
        assert!(!info.to_string().contains("s3cret-value"));
        assert_eq!(settings_info(&config(None))["token"], "not set");
    }

    #[test]
    fn an_unknown_word_is_a_usage_error() {
        let rest = vec!["edit".to_string()];
        assert_eq!(run(OutputMode::Human, &rest, &config(None)), exit::USAGE);
    }

    #[test]
    fn show_with_extra_words_is_a_usage_error() {
        let rest = vec!["show".to_string(), "extra".to_string()];
        assert_eq!(run(OutputMode::Human, &rest, &config(None)), exit::USAGE);
    }

    #[test]
    fn show_succeeds() {
        let rest = vec!["show".to_string()];
        assert_eq!(run(OutputMode::Json, &rest, &config(None)), exit::SUCCESS);
    }
}
