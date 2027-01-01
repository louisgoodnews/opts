//! The `debug` group (OPTS-192): local diagnostics that run without a control server.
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
#[path = "debug/tests/unit.rs"]
mod tests;
