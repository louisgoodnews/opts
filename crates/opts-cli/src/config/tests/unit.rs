//! Unit tests of `opts-cli/src/config.rs`.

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
