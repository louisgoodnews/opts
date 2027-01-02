//! Data-only introspection snapshot registry (OPTS-152 story D).
//!
//! Components register named providers that return plain key-value [`Snapshot`] data.
//! Calling [`SnapshotRegistry::collect`] gathers every snapshot in registration-name order
//! so CLI commands such as `opts-cli debug dump` can print them without depending on
//! application internals or external crates.

use std::collections::BTreeMap;

/// One plain data value inside an introspection [`Snapshot`].
#[derive(Debug, Clone, PartialEq)]
pub enum SnapshotValue {
    /// A boolean value.
    Bool(bool),
    /// A signed integer value.
    Int(i64),
    /// A floating-point value.
    Float(f64),
    /// A UTF-8 string value.
    Text(String),
}

impl SnapshotValue {
    /// Formats the value as a JSON fragment (using std only).
    #[must_use]
    pub fn to_json(&self) -> String {
        match self {
            Self::Bool(b) => b.to_string(),
            Self::Int(n) => n.to_string(),
            Self::Float(f) if f.is_finite() => format!("{f}"),
            Self::Float(_) => "null".to_string(),
            Self::Text(s) => json_string(s),
        }
    }
}

/// Named key-value data produced by one snapshot provider.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Snapshot {
    /// Ordered entries of this snapshot.
    pub fields: BTreeMap<String, SnapshotValue>,
}

impl Snapshot {
    /// Creates an empty snapshot.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts a field into the snapshot and returns `self` for chaining.
    #[must_use]
    pub fn with(mut self, key: impl Into<String>, value: impl Into<SnapshotValue>) -> Self {
        self.fields.insert(key.into(), value.into());
        self
    }

    /// Formats the snapshot as a JSON object string.
    #[must_use]
    pub fn to_json(&self) -> String {
        let pairs: Vec<String> = self
            .fields
            .iter()
            .map(|(k, v)| format!("{}:{}", json_string(k), v.to_json()))
            .collect();
        format!("{{{}}}", pairs.join(","))
    }
}

impl From<bool> for SnapshotValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<i64> for SnapshotValue {
    fn from(value: i64) -> Self {
        Self::Int(value)
    }
}

impl From<f64> for SnapshotValue {
    fn from(value: f64) -> Self {
        Self::Float(value)
    }
}

impl From<String> for SnapshotValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for SnapshotValue {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

type ProviderFn = Box<dyn Fn() -> Snapshot + Send + Sync>;

/// Registry of named snapshot providers, collected in sorted name order.
#[derive(Default)]
pub struct SnapshotRegistry {
    providers: BTreeMap<String, ProviderFn>,
}

impl SnapshotRegistry {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a named snapshot provider, replacing any earlier provider with the same name.
    pub fn register<F>(&mut self, name: impl Into<String>, provider: F)
    where
        F: Fn() -> Snapshot + Send + Sync + 'static,
    {
        self.providers.insert(name.into(), Box::new(provider));
    }

    /// Returns the number of registered providers.
    #[must_use]
    pub fn len(&self) -> usize {
        self.providers.len()
    }

    /// Returns `true` when no providers are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.providers.is_empty()
    }

    /// Calls every registered provider and returns the snapshots keyed by provider name.
    #[must_use]
    pub fn collect(&self) -> BTreeMap<String, Snapshot> {
        self.providers
            .iter()
            .map(|(name, f)| (name.clone(), f()))
            .collect()
    }

    /// Collects all snapshots and encodes them as a JSON object string.
    #[must_use]
    pub fn collect_json(&self) -> String {
        let entries: Vec<String> = self
            .collect()
            .iter()
            .map(|(name, snap)| format!("{}:{}", json_string(name), snap.to_json()))
            .collect();
        format!("{{{}}}", entries.join(","))
    }
}

fn json_string(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 2);
    out.push('"');
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
#[path = "introspect/tests/unit.rs"]
mod tests;
