//! Rendering of the escape report: a plain-text table and CSV. Pure.

use std::fmt::Write;

use super::{EscapeReport, Tally};

/// The report as a plain-text table.
#[must_use]
pub fn render_table(report: &EscapeReport) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "escape events:       {}", report.events);
    let _ = writeln!(out, "malformed events:    {}", report.malformed);
    let _ = writeln!(out, "distinct references: {}", report.references.len());
    let _ = writeln!(out, "\nreferences (as written):");
    table_rows(&mut out, &report.references);
    let _ = writeln!(out, "\nresolved from (directory):");
    table_rows(&mut out, &report.directories);
    out
}

fn table_rows(out: &mut String, rows: &[Tally]) {
    if rows.is_empty() {
        let _ = writeln!(out, "  (none)");
        return;
    }
    let _ = writeln!(out, "  {:>8}  path", "count");
    for row in rows {
        let _ = writeln!(out, "  {:>8}  {}", row.count, row.key);
    }
}

/// The report as CSV: a header `kind,value,count`, then one row for the totals, one for the
/// malformed events, one per reference and one per directory.
#[must_use]
pub fn render_csv(report: &EscapeReport) -> String {
    let mut out = String::from("kind,value,count\n");
    let _ = writeln!(out, "events,,{}", report.events);
    let _ = writeln!(out, "malformed,,{}", report.malformed);
    for row in &report.references {
        let _ = writeln!(out, "reference,{},{}", csv_field(&row.key), row.count);
    }
    for row in &report.directories {
        let _ = writeln!(out, "directory,{},{}", csv_field(&row.key), row.count);
    }
    out
}

/// A CSV field, quoted when it holds a comma, a quote or a line break.
fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}
