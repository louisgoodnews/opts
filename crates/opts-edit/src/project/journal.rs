//! The journal of saves: one line per event, appended and synced before the next step runs.
//! A `begin` without a matching `commit` or `recovered` marks a save that did not finish.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

use super::error::{file_err, ProjectError};

/// The journal file, relative to the project root.
pub const JOURNAL_FILE: &str = ".opts-editor/journal.log";

/// One event of the journal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JournalEntry {
    /// A save starts. `backup` is the copy of the previous file, relative to the project root.
    Begin {
        /// The save's sequence number.
        seq: u64,
        /// The tile name.
        name: String,
        /// The backup of the previous version, when there was one.
        backup: Option<String>,
    },
    /// The save finished: the target holds the new version.
    Commit {
        /// The sequence number of the save.
        seq: u64,
    },
    /// Recovery handled the unfinished save with this number.
    Recovered {
        /// The sequence number of the save.
        seq: u64,
    },
}

impl JournalEntry {
    fn to_line(&self) -> String {
        match self {
            Self::Begin { seq, name, backup } => {
                format!("begin\t{seq}\t{name}\t{}", backup.as_deref().unwrap_or("-"))
            }
            Self::Commit { seq } => format!("commit\t{seq}"),
            Self::Recovered { seq } => format!("recovered\t{seq}"),
        }
    }

    fn from_line(text: &str) -> Option<Self> {
        let parts: Vec<&str> = text.split('\t').collect();
        match parts.as_slice() {
            ["begin", seq, name, backup] => Some(Self::Begin {
                seq: seq.parse().ok()?,
                name: (*name).to_string(),
                backup: (*backup != "-").then(|| (*backup).to_string()),
            }),
            ["commit", seq] => Some(Self::Commit {
                seq: seq.parse().ok()?,
            }),
            ["recovered", seq] => Some(Self::Recovered {
                seq: seq.parse().ok()?,
            }),
            _ => None,
        }
    }
}

/// The path of the journal of the project at `root`.
#[must_use]
pub fn journal_path(root: &Path) -> PathBuf {
    root.join(JOURNAL_FILE)
}

/// Appends one entry and syncs it to disk.
///
/// # Errors
/// The journal cannot be opened, written or synced.
pub fn append(root: &Path, entry: &JournalEntry) -> Result<(), ProjectError> {
    let path = journal_path(root);
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| file_err(&path, e))?;
    let line = format!("{}\n", entry.to_line());
    file.write_all(line.as_bytes())
        .map_err(|e| file_err(&path, e))?;
    file.sync_all().map_err(|e| file_err(&path, e))
}

/// Reads every entry. A last line without a newline is a write the process died in; it is
/// ignored. Any other line that is not a journal entry is an error.
///
/// # Errors
/// The journal cannot be read, or it holds a line that is not a journal entry.
pub fn read(root: &Path) -> Result<Vec<JournalEntry>, ProjectError> {
    let path = journal_path(root);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(file_err(&path, e)),
    };
    let lines: Vec<&str> = text.split('\n').collect();
    let last = lines.len() - 1;
    let mut out = Vec::with_capacity(lines.len());
    for (index, line) in lines.iter().enumerate() {
        if line.is_empty() || (index == last && !text.ends_with('\n')) {
            continue;
        }
        match JournalEntry::from_line(line) {
            Some(entry) => out.push(entry),
            None => {
                return Err(ProjectError::Journal {
                    line: index + 1,
                    text: (*line).to_string(),
                })
            }
        }
    }
    Ok(out)
}

/// The next sequence number: one more than the highest in the journal.
#[must_use]
pub fn next_seq(entries: &[JournalEntry]) -> u64 {
    entries
        .iter()
        .map(|e| match e {
            JournalEntry::Begin { seq, .. }
            | JournalEntry::Commit { seq }
            | JournalEntry::Recovered { seq } => *seq,
        })
        .max()
        .map_or(1, |m| m + 1)
}

/// The `begin` entries that have neither a `commit` nor a `recovered` after them.
#[must_use]
pub fn unfinished(entries: &[JournalEntry]) -> Vec<JournalEntry> {
    entries
        .iter()
        .filter_map(|e| match e {
            JournalEntry::Begin { seq, .. } => Some((*seq, e)),
            _ => None,
        })
        .filter(|(seq, _)| {
            !entries.iter().any(|f| {
                matches!(f, JournalEntry::Commit { seq: s } | JournalEntry::Recovered { seq: s } if s == seq)
            })
        })
        .map(|(_, e)| e.clone())
        .collect()
}
