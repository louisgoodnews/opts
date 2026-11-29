//! The keyword blocks of an `.amf` file: which keywords exist, and how the bracketed pairs close.

use crate::AmfError;
use opts_omsi_scan::{scan_blocks, OmsiBlock};

/// The keywords the structure establishes. Any other bracketed line is an error.
const KNOWN_KEYWORDS: [&str; 5] = [
    "requires",
    "requires_end",
    "uninstall",
    "uninstall_end",
    "feedback",
];

/// The blocks of a file body, typed by keyword.
#[derive(Debug, Default)]
pub(crate) struct Sections {
    /// The `[requires]` lines, or `None` if the block is absent.
    pub(crate) requires: Option<Vec<String>>,
    /// The `[uninstall]` lines, or `None` if the block is absent.
    pub(crate) uninstall: Option<Vec<String>>,
    /// The `[feedback]` lines, or `None` if the block is absent.
    pub(crate) feedback: Option<Vec<String>>,
}

/// Checks every keyword line of the body: closed, well named, and a known keyword. `offset` is
/// the number of lines before the body, so the line numbers in errors are the file's own.
pub(crate) fn check_keyword_lines(lines: &[&str], offset: usize) -> Result<(), AmfError> {
    for (index, line) in lines.iter().enumerate() {
        if line.starts_with('[') {
            check_keyword_line(line.trim_end(), offset + index + 1)?;
        }
    }
    Ok(())
}

fn check_keyword_line(trimmed: &str, line: usize) -> Result<(), AmfError> {
    let inner = trimmed
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .ok_or(AmfError::UnterminatedKeyword { line })?;
    if inner.is_empty() || !inner.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(AmfError::BadKeyword { line });
    }
    let lower = inner.to_ascii_lowercase();
    if KNOWN_KEYWORDS.contains(&lower.as_str()) {
        Ok(())
    } else {
        Err(AmfError::UnknownKeyword {
            keyword: lower,
            line,
        })
    }
}

/// Reads the keyword blocks of a body whose first line is file line `offset + 1`.
pub(crate) fn read(body: &str, offset: usize) -> Result<Sections, AmfError> {
    let blocks = scan_blocks(body);
    let mut out = Sections::default();
    let mut index = 0;
    while index < blocks.len() {
        let block = &blocks[index];
        let line = offset + block.line_number;
        match block.keyword.as_str() {
            "requires" => {
                store_closed(&mut out.requires, &blocks, index, "requires", offset)?;
                index += 2;
            }
            "uninstall" => {
                store_closed(&mut out.uninstall, &blocks, index, "uninstall", offset)?;
                index += 2;
            }
            "feedback" => {
                if out.feedback.is_some() {
                    return Err(AmfError::DuplicateSection {
                        keyword: "feedback",
                        line,
                    });
                }
                out.feedback = Some(block.parameters.clone());
                index += 1;
            }
            // Only end markers are left: each is consumed with its opening keyword above.
            _ => return Err(AmfError::EndWithoutStart { line }),
        }
    }
    Ok(out)
}

/// Stores the lines of a `[name]` block whose `[name_end]` follows it at `index + 1`.
fn store_closed(
    slot: &mut Option<Vec<String>>,
    blocks: &[OmsiBlock],
    index: usize,
    name: &'static str,
    offset: usize,
) -> Result<(), AmfError> {
    let block = &blocks[index];
    let line = offset + block.line_number;
    if slot.is_some() {
        return Err(AmfError::DuplicateSection {
            keyword: name,
            line,
        });
    }
    let end_name = format!("{name}_end");
    let end = blocks
        .get(index + 1)
        .filter(|end| end.keyword == end_name)
        .ok_or(AmfError::UnclosedSection {
            keyword: name,
            line,
        })?;
    if !end.parameters.is_empty() {
        return Err(AmfError::StrayText {
            line: offset + end.line_number,
        });
    }
    *slot = Some(block.parameters.clone());
    Ok(())
}
