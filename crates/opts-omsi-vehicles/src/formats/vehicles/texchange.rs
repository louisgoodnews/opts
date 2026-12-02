//! Texchange masters: the `[newtexchangemaster]` blocks of a `chtex` file.
//!
//! A model names a master, not a file, in `[matl_change]`; the master lists the texture files it
//! can show and the variable that picks one. The format and the selection rule are recorded in
//! `docs/src/formats/text/texchange.md` and decision 0046.

/// One `[newtexchangemaster]` block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TexChangeMaster {
    /// The master's name as the model writes it (for example `SD80_02_texchange.bmp`).
    pub name: String,
    /// The variable whose value selects the entry.
    pub variable: String,
    /// The texture file of each entry, in file order.
    pub entries: Vec<String>,
}

impl TexChangeMaster {
    /// The entry used when no variable value is in scope: the first one in the file.
    pub fn default_entry(&self) -> Option<&str> {
        self.entries.first().map(String::as_str)
    }
}

/// Parses every `[newtexchangemaster]` block of a `chtex` file.
///
/// The German header before the first block is skipped. A block whose `[entries]` count is longer
/// than the list keeps the entries it has; a block without an `[entries]` header is dropped.
pub fn parse_texchange(text: &str) -> Vec<TexChangeMaster> {
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let mut masters = Vec::new();
    while let Some(line) = lines.next() {
        if !line.eq_ignore_ascii_case("[newtexchangemaster]") {
            continue;
        }
        let (Some(name), Some(variable), Some(header)) = (lines.next(), lines.next(), lines.next())
        else {
            break;
        };
        if !header.eq_ignore_ascii_case("[entries]") {
            continue;
        }
        let count = lines
            .next()
            .and_then(|l| l.parse::<usize>().ok())
            .unwrap_or(0);
        let entries = lines.by_ref().take(count).map(str::to_owned).collect();
        masters.push(TexChangeMaster {
            name: name.to_owned(),
            variable: variable.to_owned(),
            entries,
        });
    }
    masters
}

/// The default entry of each master in `text`, keyed by the lower-case master name.
pub fn texchange_defaults(text: &str) -> Vec<(String, String)> {
    parse_texchange(text)
        .into_iter()
        .filter_map(|m| {
            let entry = m.default_entry()?.to_owned();
            Some((m.name.to_lowercase(), entry))
        })
        .collect()
}
