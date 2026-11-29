//! The `KEY=value` header of an `.amf` file: the lines before the first keyword.

use crate::AmfError;

/// The typed header of an add-on manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmfHeader {
    /// The add-on ID (`ID=`).
    pub id: u32,
    /// The major version (`MAJOR=`).
    pub major: u32,
    /// The minor version (`MINOR=`).
    pub minor: u32,
    /// The revision (`REVISION=`).
    pub revision: u32,
    /// The beta flag (`BETA=True` or `BETA=False`).
    pub beta: bool,
}

/// The five typed keys, each set at most once.
#[derive(Default)]
struct Slots {
    id: Option<u32>,
    major: Option<u32>,
    minor: Option<u32>,
    revision: Option<u32>,
    beta: Option<bool>,
}

impl Slots {
    fn is_set(&self, key: &str) -> bool {
        match key {
            "ID" => self.id.is_some(),
            "MAJOR" => self.major.is_some(),
            "MINOR" => self.minor.is_some(),
            "REVISION" => self.revision.is_some(),
            _ => self.beta.is_some(),
        }
    }
}

/// The header keys the reader types, in canonical spelling, or `None` for any other key.
fn typed_key(key: &str) -> Option<&'static str> {
    match key.to_ascii_uppercase().as_str() {
        "ID" => Some("ID"),
        "MAJOR" => Some("MAJOR"),
        "MINOR" => Some("MINOR"),
        "REVISION" => Some("REVISION"),
        "BETA" => Some("BETA"),
        _ => None,
    }
}

/// Stores one typed value. The caller has checked that the key is not yet set.
fn store(slots: &mut Slots, key: &'static str, value: &str, line: usize) -> Result<(), AmfError> {
    let bad = AmfError::BadHeaderValue { key, line };
    if key == "BETA" {
        slots.beta = Some(match value.to_ascii_lowercase().as_str() {
            "true" => true,
            "false" => false,
            _ => return Err(bad),
        });
        return Ok(());
    }
    let number: u32 = value.parse().map_err(|_| bad)?;
    match key {
        "ID" => slots.id = Some(number),
        "MAJOR" => slots.major = Some(number),
        "MINOR" => slots.minor = Some(number),
        _ => slots.revision = Some(number),
    }
    Ok(())
}

/// Reads the header lines. Returns the typed header and the untyped extra key/value pairs.
pub(crate) fn read(lines: &[&str]) -> Result<(AmfHeader, Vec<(String, String)>), AmfError> {
    let mut slots = Slots::default();
    let mut extra = Vec::new();
    for (index, raw) in lines.iter().enumerate() {
        let line = index + 1;
        let text = raw.trim();
        if text.is_empty() {
            continue;
        }
        let (key, value) = text
            .split_once('=')
            .ok_or(AmfError::MalformedHeaderLine { line })?;
        let (key, value) = (key.trim(), value.trim());
        let Some(name) = typed_key(key) else {
            extra.push((key.to_string(), value.to_string()));
            continue;
        };
        if slots.is_set(name) {
            return Err(AmfError::DuplicateHeaderKey { key: name, line });
        }
        store(&mut slots, name, value, line)?;
    }
    let header = AmfHeader {
        id: slots.id.ok_or(AmfError::MissingHeaderKey { key: "ID" })?,
        major: slots
            .major
            .ok_or(AmfError::MissingHeaderKey { key: "MAJOR" })?,
        minor: slots
            .minor
            .ok_or(AmfError::MissingHeaderKey { key: "MINOR" })?,
        revision: slots
            .revision
            .ok_or(AmfError::MissingHeaderKey { key: "REVISION" })?,
        beta: slots
            .beta
            .ok_or(AmfError::MissingHeaderKey { key: "BETA" })?,
    };
    Ok((header, extra))
}
