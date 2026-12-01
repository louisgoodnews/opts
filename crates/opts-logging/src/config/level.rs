//! Level settings: a plain level (`debug`) or a directive list (`info,opts_bevy::control=debug`).

use std::str::FromStr;
use tracing::level_filters::LevelFilter;
use tracing_subscriber::filter::Targets;

/// A parsed level setting: the default level and the per-target directives, in the order written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LevelSpec {
    /// Level of every target without a directive. `INFO` when the text names no bare level.
    pub default: LevelFilter,
    /// Directives `target=level`. A directive covers the target and its submodules.
    pub targets: Vec<(String, LevelFilter)>,
}

/// Parses one plain level: `off`, `error`, `warn`, `info`, `debug` or `trace` (case-insensitive).
pub fn parse_level(text: &str) -> Result<LevelFilter, String> {
    let trimmed = text.trim();
    LevelFilter::from_str(trimmed).map_err(|_| {
        format!("`{trimmed}` is not a level (use off, error, warn, info, debug or trace)")
    })
}

impl LevelSpec {
    /// Parses a plain level or a comma-separated directive list. A bare level sets the default;
    /// `target=level` overrides that target and its submodules. Errors name the offending part.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut default = None;
        let mut targets = Vec::new();
        for part in text.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            match part.split_once('=') {
                Some((target, level)) => {
                    let target = target.trim();
                    if target.is_empty() {
                        return Err(format!("`{part}` has no target before `=`"));
                    }
                    targets.push((target.to_string(), parse_level(level)?));
                }
                None => {
                    if default.is_some() {
                        return Err(format!("`{part}` is a second default level"));
                    }
                    default = Some(parse_level(part)?);
                }
            }
        }
        if default.is_none() && targets.is_empty() {
            return Err("no level given".to_string());
        }
        Ok(Self {
            default: default.unwrap_or(LevelFilter::INFO),
            targets,
        })
    }

    /// The level that applies to `target`: the longest matching directive, else the default.
    pub fn level_for(&self, target: &str) -> LevelFilter {
        self.targets
            .iter()
            .filter(|(prefix, _)| is_under(target, prefix))
            .max_by_key(|(prefix, _)| prefix.len())
            .map_or(self.default, |(_, level)| *level)
    }

    /// A filter with the default level and every directive (console, ring and aggregate file).
    pub fn targets(&self) -> Targets {
        self.targets.iter().fold(
            Targets::new().with_default(self.default),
            |t, (target, level)| t.with_target(target.clone(), *level),
        )
    }

    /// A filter for one subsystem file: its prefixes at the level that applies to them, plus the
    /// directives that fall under them (so `opts_bevy::control=debug` reaches `opts-bevy.log`).
    pub fn route_filter(&self, prefixes: &[&str]) -> Targets {
        let mut filter = Targets::new();
        for prefix in prefixes {
            filter = filter.with_target(*prefix, self.level_for(prefix));
            for (target, level) in &self.targets {
                if is_under(target, prefix) {
                    filter = filter.with_target(target.clone(), *level);
                }
            }
        }
        filter
    }
}

/// True when `target` is `prefix` or a module below it (`opts_bevy::control` is under `opts_bevy`).
fn is_under(target: &str, prefix: &str) -> bool {
    target == prefix || (target.starts_with(prefix) && target[prefix.len()..].starts_with("::"))
}
