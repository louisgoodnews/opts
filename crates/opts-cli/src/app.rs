//! The `app` group (OPTS-152 Story C, OPTS-192): minimal local lifecycle/status commands.
//!
//! - `app paths`: prints OPTS data, config, log, and crash-report directories (no server needed).
//! - `app status`: checks whether the control server is reachable via `ping`.

use directories::ProjectDirs;
use serde_json::{json, Value};

use crate::client::{Client, ClientConfig};
use crate::exit;
use crate::output::{render_result, OutputMode};
use crate::run::out;

/// Resolves the platform directories OPTS uses, returning `None` if unavailable.
#[must_use]
pub fn app_paths() -> Option<Value> {
    let dirs = ProjectDirs::from("org", "opts", "opts")?;
    let data = dirs.data_local_dir();
    let config = dirs.config_dir();
    Some(json!({
        "config_dir": config.display().to_string(),
        "data_dir": data.display().to_string(),
        "log_dir": data.join("logs").display().to_string(),
        "crash_dir": data.join("crashes").display().to_string(),
    }))
}

/// Runs `app` with the words after the group name. Returns the process exit code.
#[must_use]
pub fn run(mode: OutputMode, rest: &[String], config: &ClientConfig) -> u8 {
    match rest.first().map(String::as_str) {
        Some("paths") if rest.len() == 1 => show_paths(mode),
        Some("status") if rest.len() == 1 => show_status(mode, config),
        Some("paths" | "status") => {
            errln!("`app {}` takes no arguments", rest[0]);
            exit::USAGE
        }
        Some(other) => {
            errln!("unknown app command `{other}`; expected `paths` or `status`");
            exit::USAGE
        }
        None => {
            errln!("usage: opts-cli app <paths|status>");
            exit::USAGE
        }
    }
}

fn show_paths(mode: OutputMode) -> u8 {
    let Some(paths) = app_paths() else {
        errln!("cannot determine platform directories");
        return exit::FAILURE;
    };
    if let Some(text) = render_result(mode, "app.paths", &paths) {
        out(&text);
    }
    exit::SUCCESS
}

fn show_status(mode: OutputMode, config: &ClientConfig) -> u8 {
    let mut client = Client::new(config.clone());
    match client.call("ping", Value::Null) {
        Ok(reply) => {
            let payload = json!({
                "reachable": true,
                "host": config.host,
                "port": config.port,
                "ping": reply,
            });
            if let Some(text) = render_result(mode, "app.status", &payload) {
                out(&text);
            }
            exit::SUCCESS
        }
        Err(err) => {
            let payload = json!({
                "reachable": false,
                "host": config.host,
                "port": config.port,
                "error": err.to_string(),
            });
            if let Some(text) = render_result(mode, "app.status", &payload) {
                out(&text);
            }
            exit::CONNECTION
        }
    }
}
