//! Where the control token comes from: the `OPTS_CLI_TOKEN` environment variable or a file named by
//! a path (`--cli-token-file` in the game, `--token-file` in `opts-cli`). Never the command line:
//! argv is visible to other users and stays in the shell history (OPTS-004).

use std::ffi::OsString;
use std::path::Path;

use serde_json::{json, Value};

/// Environment variable that holds the control token.
pub const TOKEN_ENV: &str = "OPTS_CLI_TOKEN";

/// The token from the environment or from `file`; `None` when neither is set.
///
/// # Errors
/// Both sources are given, the file cannot be read, or the environment value is not UTF-8.
pub fn from_sources(file: Option<&Path>) -> Result<Option<String>, String> {
    let file_text = file.map(read_token_file).transpose()?;
    combine(file_text, std::env::var_os(TOKEN_ENV))
}

/// Reads the first line of a token file. On Unix a file that group or others can read
/// (`mode & 0o077 != 0`) is refused, so other local accounts cannot take the token (OPTS-004).
fn read_token_file(path: &Path) -> Result<String, String> {
    refuse_shared_file(path)?;
    std::fs::read_to_string(path)
        .map(|t| t.trim_end_matches(['\n', '\r']).to_string())
        .map_err(|e| format!("cannot read the token file {}: {e}", path.display()))
}

/// Refuses a file whose permission bits give group or others any access.
#[cfg(unix)]
fn refuse_shared_file(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let meta = std::fs::metadata(path)
        .map_err(|e| format!("cannot read the token file {}: {e}", path.display()))?;
    let mode = meta.permissions().mode() & 0o777;
    if mode & 0o077 != 0 {
        return Err(format!(
            "the token file {} is readable by group or others (mode {mode:o}); make it 0600",
            path.display()
        ));
    }
    Ok(())
}

/// Other platforms have no mode bits to check here.
#[cfg(not(unix))]
fn refuse_shared_file(_path: &Path) -> Result<(), String> {
    Ok(())
}

/// Picks the single source that is set; setting both is an error.
fn combine(file_text: Option<String>, env: Option<OsString>) -> Result<Option<String>, String> {
    match (file_text, env) {
        (Some(_), Some(_)) => Err(format!("set either {TOKEN_ENV} or a token file, not both")),
        (Some(text), None) => Ok(Some(text)),
        (None, Some(value)) => value
            .into_string()
            .map(Some)
            .map_err(|_| format!("{TOKEN_ENV} is not valid UTF-8")),
        (None, None) => Ok(None),
    }
}

/// `auth` without a token argument sends the configured token; other methods are unchanged.
pub fn with_auth_token(method: &str, params: Value, token: Option<&str>) -> Value {
    let Some(token) = token.filter(|_| method == "auth") else {
        return params;
    };
    let mut obj = match params {
        Value::Object(m) => m,
        _ => serde_json::Map::new(),
    };
    obj.entry("token").or_insert_with(|| json!(token));
    Value::Object(obj)
}

#[cfg(test)]
#[path = "token/tests/unit.rs"]
mod tests;
