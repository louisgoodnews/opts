//! Scope resolution for application, crate, module (`module_path!()`), and file (`file!()`).
//!
//! When multiple rules match a log site, the most specific match wins:
//! `File` > `Module` (longest prefix) > `Crate` > `Application` (OPTS-152 story L).

use tracing::Level;

/// Target specificity of a logging scope rule, ordered from least to most specific.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScopeTarget {
    /// Fallback scope for the whole application.
    Application,
    /// Matches a crate root name (for example `opts_sim`).
    Crate(String),
    /// Matches a module path prefix (for example `opts_bevy::control`).
    Module(String),
    /// Matches a single source file path (for example `crates/opts-sim/src/engine.rs`).
    File(String),
}

/// One scope rule binding a [`ScopeTarget`] to a minimum [`Level`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeRule {
    /// What this rule matches.
    pub target: ScopeTarget,
    /// Minimum level enabled when this rule wins.
    pub min_level: Level,
}

impl ScopeRule {
    /// Creates a new scope rule.
    #[must_use]
    pub fn new(target: ScopeTarget, min_level: Level) -> Self {
        Self { target, min_level }
    }
}

/// Resolves the winning minimum [`Level`] for a `(module_path, file_path)` call site.
///
/// Precedence: exact file match (suffix-tolerant for relative paths) > longest matching module
/// prefix > exact crate match > application rule.
#[must_use]
pub fn resolve_level(rules: &[ScopeRule], module_path: &str, file_path: &str) -> Option<Level> {
    let crate_name = module_path.split("::").next().unwrap_or(module_path);
    let mut best: Option<((u8, usize), Level)> = None;

    for rule in rules {
        let rank = match &rule.target {
            ScopeTarget::Application => Some((0, 0)),
            ScopeTarget::Crate(c) if c == crate_name => Some((1, c.len())),
            ScopeTarget::Module(m) if module_matches(module_path, m) => Some((2, m.len())),
            ScopeTarget::File(f) if file_matches(file_path, f) => Some((3, f.len())),
            _ => None,
        };
        if let Some(score) = rank {
            if best.is_none_or(|(prev, _)| score > prev) {
                best = Some((score, rule.min_level));
            }
        }
    }

    best.map(|(_, level)| level)
}

/// Returns `true` when `level` is enabled at `(module_path, file_path)` under `rules`.
#[must_use]
pub fn is_enabled(rules: &[ScopeRule], module_path: &str, file_path: &str, level: Level) -> bool {
    resolve_level(rules, module_path, file_path).is_some_and(|min| level <= min)
}

fn module_matches(module_path: &str, prefix: &str) -> bool {
    module_path == prefix
        || module_path
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with("::"))
}

fn file_matches(file_path: &str, pattern: &str) -> bool {
    let norm_file = file_path.replace('\\', "/");
    let norm_pat = pattern.replace('\\', "/");
    norm_file == norm_pat || norm_file.ends_with(&format!("/{norm_pat}"))
}

#[cfg(test)]
#[path = "scope/tests/unit.rs"]
mod tests;
