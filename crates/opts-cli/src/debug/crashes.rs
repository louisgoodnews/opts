//! Crash-report listing for `opts-cli debug crashes <dir>` (OPTS-192).
//!
//! Reads file names only, so it works with no control server running. The file name rule is the
//! one `opts-debugging` writes (`crash::write_panic_report`):
//! `opts-crash-<unix seconds>-<pid>.txt`, with `-<n>` before `.txt` when a name was taken.

use std::path::Path;

use serde_json::json;

use crate::exit;
use crate::output::{render_result, OutputMode};
use crate::run::out;

/// One crash report found in a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrashReport {
    /// The file name, as it is on disk.
    pub file: String,
    /// Seconds since the Unix epoch when the report was written.
    pub unix_time: u64,
    /// Process id of the crashed process.
    pub pid: u32,
}

/// Parses a crash report file name; `None` for any other name.
#[must_use]
pub fn parse_name(file: &str) -> Option<CrashReport> {
    let stem = file.strip_prefix("opts-crash-")?.strip_suffix(".txt")?;
    let mut parts = stem.split('-');
    let unix_time = parts.next()?.parse().ok()?;
    let pid = parts.next()?.parse().ok()?;
    match parts.next() {
        None => {}
        Some(n) if n.parse::<u32>().is_ok() => {}
        Some(_) => return None,
    }
    if parts.next().is_some() {
        return None;
    }
    Some(CrashReport {
        file: file.to_string(),
        unix_time,
        pid,
    })
}

/// The crash reports in `dir`, newest first; an empty list when the folder has none.
///
/// # Errors
///
/// Returns the I/O error when the folder cannot be read.
pub fn list(dir: &Path) -> std::io::Result<Vec<CrashReport>> {
    let mut reports: Vec<CrashReport> = std::fs::read_dir(dir)?
        .filter_map(Result::ok)
        .filter_map(|e| parse_name(&e.file_name().to_string_lossy()))
        .collect();
    reports.sort_by(|a, b| {
        b.unix_time
            .cmp(&a.unix_time)
            .then(b.pid.cmp(&a.pid))
            .then(b.file.cmp(&a.file))
    });
    Ok(reports)
}

/// Runs `debug crashes <dir>` and returns the process exit code.
#[must_use]
pub fn crashes(mode: OutputMode, args: &[String]) -> u8 {
    let [dir] = args else {
        errln!("usage: opts-cli debug crashes <dir>");
        return exit::USAGE;
    };
    let reports = match list(Path::new(dir)) {
        Ok(reports) => reports,
        Err(e) => {
            errln!("cannot read {dir}: {e}");
            return exit::FAILURE;
        }
    };
    match mode {
        OutputMode::Json => {
            let items: Vec<_> = reports
                .iter()
                .map(|r| json!({ "file": r.file, "unix_time": r.unix_time, "pid": r.pid }))
                .collect();
            if let Some(text) = render_result(mode, "debug.crashes", &json!({ "reports": items })) {
                out(&text);
            }
        }
        OutputMode::Human => {
            for r in &reports {
                out(&format!("{}  pid {}  {}", r.unix_time, r.pid, r.file));
            }
        }
        OutputMode::Quiet => {}
    }
    exit::SUCCESS
}

#[cfg(test)]
#[path = "crashes/tests/unit.rs"]
mod tests;
