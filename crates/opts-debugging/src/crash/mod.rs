//! Crash reports: a panic hook that writes a plain-text report file before the previous hook runs.
//!
//! [`install_panic_hook`] sets the hook once at start-up. On a panic the hook writes one file
//! `opts-crash-<unix seconds>-<pid>.txt` into the given directory and then calls the hook that
//! was installed before, so the normal panic output still appears. The report format and the
//! redaction rule are described in the crate README. Writing never panics: a failure prints
//! one line to stderr.

pub mod recent;
pub mod report;

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, TryLockError};
use std::time::{SystemTime, UNIX_EPOCH};

pub use recent::RecentLines;
pub use report::{build_report, redact_args, PanicSite, ReportInput};

/// How many file names are tried before giving up when a name is already taken.
const MAX_NAME_ATTEMPTS: u32 = 100;

/// What a crash report says about the program, besides the panic itself.
#[derive(Debug, Clone)]
pub struct CrashContext {
    version: String,
    recent: Option<Arc<Mutex<RecentLines>>>,
}

impl CrashContext {
    /// Creates a context with the crate version the caller wants in reports and no log lines.
    #[must_use]
    pub fn new(version: impl Into<String>) -> Self {
        Self {
            version: version.into(),
            recent: None,
        }
    }

    /// Adds the shared buffer whose lines are copied into each report.
    ///
    /// The caller keeps its own handle and pushes log lines into it; the hook reads it at
    /// panic time.
    #[must_use]
    pub fn with_recent_lines(mut self, lines: Arc<Mutex<RecentLines>>) -> Self {
        self.recent = Some(lines);
        self
    }

    /// Returns the version text written into reports.
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }
}

/// Installs a panic hook that writes a crash report into `dir`, then calls the previous hook.
///
/// Call it once, early in `main`. It replaces the hook that was set before; that hook is kept
/// and still runs after the report is written.
pub fn install_panic_hook(dir: &Path, context: CrashContext) {
    let dir = dir.to_path_buf();
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = panic_message(info);
        let (file, line, column) = match info.location() {
            Some(loc) => (loc.file(), loc.line(), loc.column()),
            None => ("<unknown>", 0, 0),
        };
        let site = PanicSite {
            message: &message,
            file,
            line,
            column,
        };
        match write_panic_report(&dir, &context, &site) {
            Ok(path) => note(&format!("crash report written to {}", path.display())),
            Err(err) => note(&format!("could not write crash report: {err}")),
        }
        previous(info);
    }));
}

/// Writes the crash report for one panic into `dir` and returns the file it wrote.
///
/// The backtrace is captured here with [`std::backtrace::Backtrace::force_capture`]. The file
/// name is `opts-crash-<unix seconds>-<pid>.txt`; a number is added when that name is taken.
///
/// # Errors
///
/// Returns the I/O error when the directory cannot be created or the file cannot be written.
pub fn write_panic_report(
    dir: &Path,
    context: &CrashContext,
    site: &PanicSite<'_>,
) -> io::Result<PathBuf> {
    let unix_time = unix_seconds();
    let pid = std::process::id();
    let backtrace = std::backtrace::Backtrace::force_capture().to_string();
    let recent = context
        .recent
        .as_deref()
        .map_or_else(Vec::new, recent_snapshot);
    let args: Vec<String> = std::env::args().collect();
    let input = ReportInput {
        unix_time,
        pid,
        version: &context.version,
        site: *site,
        args: &args,
        backtrace: &backtrace,
        recent: &recent,
    };
    write_new_file(dir, unix_time, pid, &build_report(&input))
}

/// Extracts the message from a panic payload; other payload types get a placeholder.
fn panic_message(info: &PanicHookInfo<'_>) -> String {
    let payload = info.payload();
    if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_string()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        "<non-text panic payload>".to_string()
    }
}

/// Copies the lines out of the shared buffer without waiting on a lock the panicking thread holds.
fn recent_snapshot(lines: &Mutex<RecentLines>) -> Vec<String> {
    match lines.try_lock() {
        Ok(guard) => guard.snapshot(),
        Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner().snapshot(),
        Err(TryLockError::WouldBlock) => Vec::new(),
    }
}

/// Creates the first free report file name in `dir` and writes `text` into it.
fn write_new_file(dir: &Path, unix_time: u64, pid: u32, text: &str) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    for attempt in 0..MAX_NAME_ATTEMPTS {
        let name = if attempt == 0 {
            format!("opts-crash-{unix_time}-{pid}.txt")
        } else {
            format!("opts-crash-{unix_time}-{pid}-{attempt}.txt")
        };
        let path = dir.join(name);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                file.write_all(text.as_bytes())?;
                return Ok(path);
            }
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(err),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "no free crash report file name",
    ))
}

/// Returns the current time in whole seconds since the UNIX epoch, or 0 if the clock is before it.
fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// Prints one line to stderr; a failed write is ignored so the hook never panics.
fn note(message: &str) {
    let _ = writeln!(io::stderr(), "opts-debugging: {message}");
}
