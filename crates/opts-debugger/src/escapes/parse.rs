//! Line parsing and tallying of the escape events. Pure.

use std::collections::BTreeMap;

use super::{EscapeReport, Tally, ESCAPE_TARGET};

/// Reads every escape event in `text` (one log line per event) and tallies them. Lines that are
/// not escape events are skipped without being counted.
#[must_use]
pub fn parse_escapes(text: &str) -> EscapeReport {
    let mut report = EscapeReport::default();
    let mut references: BTreeMap<String, u64> = BTreeMap::new();
    let mut directories: BTreeMap<String, u64> = BTreeMap::new();
    for line in text.lines() {
        let Some((reference, from)) = parse_line(line) else {
            continue;
        };
        report.events += 1;
        match &reference {
            Some(r) => *references.entry(r.clone()).or_insert(0) += 1,
            None => report.malformed += 1,
        }
        match &from {
            Some(d) => *directories.entry(d.clone()).or_insert(0) += 1,
            None if reference.is_some() => report.malformed += 1,
            None => {}
        }
    }
    report.references = tally(references);
    report.directories = tally(directories);
    report
}

/// The `(reference, from)` fields of a `WARN` line on the escape target, or `None` for any other
/// line. A matching line whose fields are missing gives `None` for the missing field.
fn parse_line(line: &str) -> Option<(Option<String>, Option<String>)> {
    let mut words = line.split_whitespace();
    let (_timestamp, level, target) = (words.next()?, words.next()?, words.next()?);
    if level != "WARN" || target != ESCAPE_TARGET {
        return None;
    }
    // The fields are the last `{...}` group of the line, after the message.
    let body = line
        .rfind('{')
        .and_then(|open| line[open + 1..].strip_suffix('}'))
        .unwrap_or("");
    let mut reference = None;
    let mut from = None;
    for pair in body.split(", ") {
        match pair.split_once('=') {
            Some(("reference", value)) => reference = Some(value.to_string()),
            Some(("from", value)) => from = Some(value.to_string()),
            _ => {}
        }
    }
    Some((reference, from))
}

/// The map's entries as tallies, most frequent first. Ties keep the map's key order.
fn tally(map: BTreeMap<String, u64>) -> Vec<Tally> {
    let mut rows: Vec<Tally> = map
        .into_iter()
        .map(|(key, count)| Tally { key, count })
        .collect();
    rows.sort_by_key(|row| std::cmp::Reverse(row.count));
    rows
}
