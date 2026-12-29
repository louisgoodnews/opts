//! Crash reports: a panic hook that writes a plain-text report file before the previous hook runs.
//!
//! [`install_panic_hook`] sets the hook once at start-up. On a panic the hook writes one file
//! `opts-crash-<unix seconds>-<pid>.txt` into the given directory, optionally notifies a caller
//! sink (for example `opts-logging`), and then calls the previous hook. Writing never panics.

pub mod recent;
pub mod report;
mod writer;

use std::fmt;
use std::io;
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, TryLockError};

pub use recent::RecentLines;
pub use report::{build_report, redact_args, redact_config, PanicSite, ReportInput};
use writer::{note, unix_seconds, write_new_file};

/// Optional callback invoked with a formatted crash summary after a report is written.
pub type ReportSink = Arc<dyn Fn(&str) + Send + Sync>;

/// What a crash report says about the program, besides the panic itself.
#[derive(Clone)]
pub struct CrashContext {
    version: String,
    recent: Option<Arc<Mutex<RecentLines>>>,
    config: Vec<String>,
    on_report: Option<ReportSink>,
}

impl fmt::Debug for CrashContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CrashContext")
            .field("version", &self.version)
            .field("recent", &self.recent)
            .field("config", &self.config)
            .field("on_report", &self.on_report.is_some())
            .finish()
    }
}

impl CrashContext {
    /// Creates a context with the crate version the caller wants in reports and no log lines.
    #[must_use]
    pub fn new(version: impl Into<String>) -> Self {
        Self {
            version: version.into(),
            recent: None,
            config: Vec::new(),
            on_report: None,
        }
    }

    /// Adds configuration key-value pairs; sensitive keys are redacted before storage.
    #[must_use]
    pub fn with_config(mut self, entries: &[(String, String)]) -> Self {
        self.config = redact_config(entries);
        self
    }

    /// Adds the shared buffer whose lines are copied into each report.
    #[must_use]
    pub fn with_recent_lines(mut self, lines: Arc<Mutex<RecentLines>>) -> Self {
        self.recent = Some(lines);
        self
    }

    /// Registers a sink callback invoked with a summary line after a crash report is written.
    #[must_use]
    pub fn with_report_sink(mut self, sink: ReportSink) -> Self {
        self.on_report = Some(sink);
        self
    }

    /// Returns the version text written into reports.
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    /// Calls the registered report sink, if any, with `message`.
    pub fn notify_report(&self, message: &str) {
        if let Some(sink) = &self.on_report {
            sink(message);
        }
    }
}

/// Installs a panic hook that writes a crash report into `dir`, then calls the previous hook.
pub fn install_panic_hook(dir: &Path, context: CrashContext) {
    let dir = dir.to_path_buf();
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = panic_message(info);
        let (file, line, column) = info.location().map_or(("<unknown>", 0, 0), |loc| {
            (loc.file(), loc.line(), loc.column())
        });
        let site = PanicSite {
            message: &message,
            file,
            line,
            column,
        };
        let summary = match write_panic_report(&dir, &context, &site) {
            Ok(path) => format!("crash report written to {}", path.display()),
            Err(err) => format!("could not write crash report: {err}"),
        };
        context.notify_report(&summary);
        note(&summary);
        previous(info);
    }));
}

/// Writes the crash report for one panic into `dir` and returns the file it wrote.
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
        config: &context.config,
    };
    write_new_file(dir, unix_time, pid, &build_report(&input))
}

fn panic_message(info: &PanicHookInfo<'_>) -> String {
    let payload = info.payload();
    payload
        .downcast_ref::<&str>()
        .map(|text| (*text).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "<non-text panic payload>".to_string())
}

fn recent_snapshot(lines: &Mutex<RecentLines>) -> Vec<String> {
    match lines.try_lock() {
        Ok(guard) => guard.snapshot(),
        Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner().snapshot(),
        Err(TryLockError::WouldBlock) => Vec::new(),
    }
}
