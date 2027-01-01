//! Unit tests of `opts-cli/src/debug.rs`.

use super::*;
use std::time::Duration;

fn cfg(host: &str, port: u16, timeout_ms: u64) -> ClientConfig {
    ClientConfig {
        host: host.to_owned(),
        port,
        token: Some("secret-token".to_owned()),
        timeout: Duration::from_millis(timeout_ms),
    }
}

#[test]
fn a_missing_folder_is_a_failure() {
    let rest = vec!["crashes".to_string(), "/no/such/crash/dir".to_string()];
    assert_eq!(
        run(OutputMode::Human, &rest, &cfg("127.0.0.1", 44201, 1000)),
        exit::FAILURE
    );
}

#[test]
fn a_missing_folder_argument_is_a_usage_error() {
    let rest = vec!["crashes".to_string()];
    assert_eq!(
        run(OutputMode::Human, &rest, &cfg("127.0.0.1", 44201, 1000)),
        exit::USAGE
    );
}

#[test]
fn dump_succeeds_and_never_exposes_token_value() {
    let config = cfg("127.0.0.1", 44201, 1000);
    let snaps = client_snapshots(&config).collect();
    assert!(snaps.contains_key("build"));
    assert!(snaps.contains_key("client"));
    let json = client_snapshots(&config).collect_json();
    assert!(!json.contains("secret-token"));
    assert_eq!(
        run(OutputMode::Quiet, &["dump".into()], &config),
        exit::SUCCESS
    );
}

#[test]
fn check_passes_for_valid_config_and_fails_for_zero_port() {
    assert_eq!(
        run(
            OutputMode::Quiet,
            &["check".into()],
            &cfg("127.0.0.1", 44201, 1000)
        ),
        exit::SUCCESS
    );
    assert_eq!(
        run(
            OutputMode::Quiet,
            &["check".into()],
            &cfg("127.0.0.1", 0, 1000)
        ),
        exit::FAILURE
    );
}
