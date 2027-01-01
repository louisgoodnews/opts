//! Rejected-escape reader (OPTS-096, reads the events of OPTS-109).
//!
//! `opts-omsi-reader` rejects a `..` that climbs above the install root and logs each rejection as
//! a `WARN` on the `opts_omsi_reader::escape` target, with two fields: `reference` (the reference
//! as written) and `from` (the directory it was resolved from). The game writes its log in the
//! text format of `opts-logging` (`layer/file.rs`), one event per line:
//!
//! `2026-11-27T10:00:00.000Z  WARN   opts_omsi_reader::escape  <message>  {reference=<r>, from=<d>}`
//!
//! This module parses such lines and tallies them: the number of events, the distinct references
//! with their counts, and the directories they were resolved from. The event carries no source
//! file, so the directories are grouped only by their own path. The library is pure: the binary
//! reads the log and prints [`escapes_report`]; nothing is written.

mod parse;
mod render;

pub use parse::parse_escapes;
pub use render::{render_csv, render_table};

/// The target of the escape events of `opts-omsi-reader`. Written as a literal here so that this
/// crate does not depend on the base crate.
pub const ESCAPE_TARGET: &str = "opts_omsi_reader::escape";

/// The output format of the report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// A plain-text table (the default).
    Table,
    /// Comma-separated rows: `kind,value,count`.
    Csv,
}

/// One row of a tally: a key and how many events named it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tally {
    /// The reference as written, or the directory it was resolved from.
    pub key: String,
    /// The number of events with this key.
    pub count: u64,
}

/// The tallies of a log's escape events.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EscapeReport {
    /// The escape events found (including malformed ones).
    pub events: u64,
    /// Events missing the `reference` or the `from` field.
    pub malformed: u64,
    /// The distinct references, most frequent first (ties by name).
    pub references: Vec<Tally>,
    /// The distinct directories, most frequent first (ties by path).
    pub directories: Vec<Tally>,
}

/// Parses the log `text` and renders its escape report in `format`.
#[must_use]
pub fn escapes_report(text: &str, format: Format) -> String {
    let report = parse_escapes(text);
    match format {
        Format::Table => render_table(&report),
        Format::Csv => render_csv(&report),
    }
}
