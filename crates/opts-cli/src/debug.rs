//! The `debug` group (ISS-192): local diagnostics that run without a control server.
//!
//! - `debug crashes <dir>`: lists crash reports in a folder, newest first.
//! - `debug dump`: collects client-side introspection snapshots from `opts-debugging`.
//! - `debug check`: runs client-side health checks from `opts-debugging`.

use crate::client::ClientConfig;
use crate::exit;
use crate::output::OutputMode;

mod crashes;
mod diagnostics;

pub use crashes::{list, parse_name, CrashReport};
pub use diagnostics::{client_health_checks, client_snapshots};

/// Runs `debug` with the words after the group name. Returns the process exit code.
#[must_use]
pub fn run(mode: OutputMode, rest: &[String], config: &ClientConfig) -> u8 {
    match rest.first().map(String::as_str) {
        Some("crashes") => crashes::crashes(mode, &rest[1..]),
        Some("dump") => diagnostics::dump(mode, &rest[1..], config),
        Some("check") => diagnostics::check(mode, &rest[1..], config),
        Some(other) => {
            errln!("unknown debug command `{other}`; expected `crashes <dir>`, `dump`, or `check`");
            exit::USAGE
        }
        None => {
            errln!("usage: opts-cli debug <crashes <dir>|dump|check>");
            exit::USAGE
        }
    }
}

#[cfg(test)]
mod tests {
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
}
