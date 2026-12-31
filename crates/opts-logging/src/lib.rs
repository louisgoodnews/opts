//! # 🪵 `opts-logging` — Unified Diagnostics Subsystem for OPTS
//!
//! Foundational logging and diagnostic infrastructure for the Open Public Transport Simulator.
//!
//! `opts-logging` provides:
//! - **Non-blocking asynchronous writers:** Thread-safe, non-blocking disk and console appenders
//!   preventing logging I/O from stalling simulation loops or rendering frames.
//! - **Subsystem file routing:** Routes log events based on module targets (`opts_core`, `opts_sim`,
//!   `opts_bevy`, `opts_gui`, `opts_game`, `opts_tools`) to dedicated log files as well as a centralized `opts.log`.
//! - **ANSI color formatting:** Clean badges, compact millisecond timestamps, and inline span hierarchies.
//! - **Rolling log rotation & retention:** Daily, hourly, and size-based (`RotationPolicy::Size`)
//!   rotation plus automated pruning of old log files.
//! - **Redaction:** [`mod@redact`] masks sensitive keys (`token`, `key`, `secret`, `password`, etc.)
//!   with [`redact::REDACTED`].
//! - **Post-mortem crash telemetry:** Panic hook writing full stack backtraces and crash reports to `panics.log`.
//!
//! ## Queue & Drop Policy
//!
//! Console and file writers use `tracing_appender::non_blocking`, which buffers up to **128,000
//! lines** in a bounded lossy queue on a background thread. When the queue is full, new records are
//! dropped on the caller thread so logging I/O never blocks simulation or rendering frames.
//!
//! ## Quick Start
//!
//! ```no_run
//! use opts_logging::prelude::*;
//!
//! fn main() -> Result<(), LogError> {
//!     // Initialize logging with default options (holds non-blocking worker threads)
//!     let _guard = opts_logging::init_default()?;
//!
//!     tracing::info!("OPTS simulation engine initialized");
//!     Ok(())
//! }
//! ```
//!
//! ## Invariant Boundaries
//!
//! `opts-logging` is a Layer 0 crate. It **never** depends on any internal OPTS crate.

#![deny(unsafe_code)]
#![warn(missing_docs)]

pub mod config;
pub mod context;
pub mod error;
pub mod guard;
pub mod init;
pub mod layer;
pub mod panic;
pub mod prelude;
pub mod redact;
pub mod rotation;
pub mod scope;
pub mod size_writer;
pub mod stream_trace;

pub use config::{
    AnsiMode, ConsoleConfig, ConsoleVerbosity, FilesConfig, LogConfig, LogFormat, RetentionPolicy,
    RotationPolicy,
};
pub use context::{context_span, with_context_id};
pub use error::{LogError, LogResult};
pub use guard::LogGuard;
pub use init::{init, init_default, init_from_env, set_global_level, set_level};
pub use layer::ring::{recent as recent_logs, LogQuery, LogRecord};
pub use panic::install_panic_hook;
pub use redact::{is_sensitive_key, redact_text, redact_value, DEFAULT_SENSITIVE_KEYS, REDACTED};
pub use rotation::apply_retention;
pub use scope::{is_enabled as is_scope_enabled, resolve_level, ScopeRule, ScopeTarget};
pub use size_writer::SizeRollingWriter;
