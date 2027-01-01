//! Configuration types and loading logic for `opts-logging`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::error::{LogError, LogResult};

mod level;
mod policy;
mod sinks;

pub use level::{parse_level, LevelSpec};
pub use policy::{AnsiMode, ConsoleVerbosity, LogFormat, RetentionPolicy, RotationPolicy};
pub use sinks::{ConsoleConfig, FilesConfig};

/// Global logging configuration schema.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogConfig {
    /// Global default log level (e.g. "info", "debug", "warn", "error", "trace").
    #[serde(default = "default_global_level")]
    pub level: String,

    /// Per-target level overrides (e.g. "wgpu" -> "warn", "opts_sim" -> "trace").
    #[serde(default)]
    pub per_target: BTreeMap<String, String>,

    /// Console output options.
    #[serde(default)]
    pub console: ConsoleConfig,

    /// File logging options.
    #[serde(default)]
    pub files: FilesConfig,

    /// Log record format (Text or Json).
    #[serde(default)]
    pub format: LogFormat,
}

fn default_global_level() -> String {
    "info".to_string()
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            level: default_global_level(),
            per_target: BTreeMap::new(),
            console: ConsoleConfig::default(),
            files: FilesConfig::default(),
            format: LogFormat::Text,
        }
    }
}

impl LogConfig {
    /// Loads and parses configuration from a TOML file.
    pub fn from_file(path: impl AsRef<Path>) -> LogResult<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Self = toml::from_str(&content)?;
        config.validate()?;
        Ok(config)
    }

    /// Returns the level setting parsed into a default level and per-target directives.
    pub fn level_spec(&self) -> LogResult<LevelSpec> {
        LevelSpec::parse(&self.level).map_err(|e| {
            LogError::InvalidConfig(format!("log level \"{}\" is not valid: {e}", self.level))
        })
    }

    /// Sets the level from a named source (for example `OPTS_LOG_LEVEL` or `--log-level`).
    /// A value that does not parse is an error that names the source and the value.
    pub fn set_level_from(&mut self, source: &str, value: &str) -> LogResult<()> {
        LevelSpec::parse(value).map_err(|e| {
            LogError::InvalidConfig(format!(
                "{source}=\"{value}\" is not a valid log level: {e}"
            ))
        })?;
        self.level = value.trim().to_string();
        Ok(())
    }

    /// Loads configuration using the precedence `file -> env -> flags` (OPTS-152 story L).
    ///
    /// Starts from `path` (when provided) or [`Self::default`], overlays recognized
    /// environment variables, then applies `flag_level` (when provided), and validates.
    pub fn load_with_precedence(path: Option<&Path>, flag_level: Option<&str>) -> LogResult<Self> {
        let mut config = match path {
            Some(p) => Self::from_file(p)?,
            None => Self::default(),
        };
        config.apply_env_overrides()?;
        if let Some(level) = flag_level {
            config.set_level_from("--log-level", level)?;
        }
        config.validate()?;
        Ok(config)
    }

    /// Loads defaults and overrides from environment variables:
    /// - `OPTS_LOG_LEVEL` or `RUST_LOG` sets the level: a plain level or a directive list such as
    ///   `info,opts_bevy::control=debug`. A value that does not parse is an error.
    /// - `OPTS_LOG_CONSOLE` overrides console enabled (true/false)
    /// - `OPTS_LOG_DIR` overrides the file logging directory
    /// - `OPTS_LOG_FORMAT` overrides format ("json" or "text")
    pub fn from_env() -> LogResult<Self> {
        let mut config = Self::default();
        config.apply_env_overrides()?;
        Ok(config)
    }

    /// Overlays recognized environment variables onto `self`.
    fn apply_env_overrides(&mut self) -> LogResult<()> {
        if let Some((name, lvl)) = level_from_env() {
            self.set_level_from(name, &lvl)?;
        }
        if let Ok(console_flag) = std::env::var("OPTS_LOG_CONSOLE") {
            if let Ok(b) = console_flag.trim().parse::<bool>() {
                self.console.enabled = b;
            }
        }
        if let Ok(dir_str) = std::env::var("OPTS_LOG_DIR") {
            let trimmed = dir_str.trim();
            if !trimmed.is_empty() {
                self.files.directory = PathBuf::from(trimmed);
            }
        }
        if let Ok(fmt_str) = std::env::var("OPTS_LOG_FORMAT") {
            match fmt_str.trim().to_lowercase().as_str() {
                "json" => self.format = LogFormat::Json,
                "text" => self.format = LogFormat::Text,
                _ => {}
            }
        }
        Ok(())
    }

    /// Validates the configuration to ensure invariants are upheld.
    pub fn validate(&self) -> LogResult<()> {
        if self.level.trim().is_empty() {
            return Err(LogError::InvalidConfig(
                "global log level cannot be empty".to_string(),
            ));
        }
        self.level_spec()?;
        for (target, lvl) in &self.per_target {
            parse_level(lvl).map_err(|e| {
                LogError::InvalidConfig(format!(
                    "log level for target `{target}` is not valid: {e}"
                ))
            })?;
        }

        if self.files.enabled {
            if self.files.directory.as_os_str().is_empty() {
                return Err(LogError::InvalidConfig(
                    "log directory cannot be empty when file logging is enabled".to_string(),
                ));
            }

            // Validate rotation and retention compatibility
            match (&self.files.rotation, &self.files.retention) {
                (RotationPolicy::Daily, RetentionPolicy::Days(0)) => {
                    return Err(LogError::InvalidConfig(
                        "retention days must be greater than 0 for daily rotation".to_string(),
                    ));
                }
                (RotationPolicy::Size { max_bytes: 0 }, _) => {
                    return Err(LogError::InvalidConfig(
                        "max_bytes must be greater than 0 for size rotation".to_string(),
                    ));
                }
                _ => {}
            }
        }

        Ok(())
    }
}

/// The first of `OPTS_LOG_LEVEL` and `RUST_LOG` that is set and not blank, with its name.
fn level_from_env() -> Option<(&'static str, String)> {
    for name in ["OPTS_LOG_LEVEL", "RUST_LOG"] {
        if let Ok(value) = std::env::var(name) {
            return (!value.trim().is_empty()).then_some((name, value));
        }
    }
    None
}
