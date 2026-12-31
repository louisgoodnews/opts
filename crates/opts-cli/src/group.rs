//! Command groups of `opts-cli` that run locally, without a control server, modelled as data.
//!
//! The template groups are `app`, `debug`, `log`, `config` and `version`. `version`,
//! `completions`, `config`, `log` and `debug` exist as local groups; the control-protocol methods
//! stay one group that is sent to the server (decision D1 of ISS-152; named `control`, with the
//! `app` group's commands still to be decided). A word that names a local group is handled here
//! before any connection is made.

use crate::client::ClientConfig;
use crate::output::OutputMode;

/// A command group that is answered by the client itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandGroup {
    /// `opts-cli app <paths|status>`: platform directories and control-server reachability.
    App,
    /// `opts-cli version`: the versions of this client, the protocol and the toolchain.
    Version,
    /// `opts-cli completions <shell>`: a shell completion script generated from the commands.
    Completions,
    /// `opts-cli config show`: the settings this client connects with (ISS-192).
    Config,
    /// `opts-cli log tail <file>`: the last lines of a log file, read locally (ISS-192).
    Log,
    /// `opts-cli debug <crashes|dump|check>`: local crash reports, snapshots and health checks.
    Debug,
}

impl CommandGroup {
    /// Every local group, in the order the help lists them.
    pub const ALL: &'static [Self] = &[
        Self::App,
        Self::Version,
        Self::Completions,
        Self::Config,
        Self::Log,
        Self::Debug,
    ];

    /// The word on the command line that names the group.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::App => "app",
            Self::Version => "version",
            Self::Completions => "completions",
            Self::Config => "config",
            Self::Log => "log",
            Self::Debug => "debug",
        }
    }

    /// The group a first command word names, or `None` when the word is a protocol method.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|g| g.word() == word)
    }

    /// Runs the group's command and prints its result; `rest` holds the words after the group
    /// name. Returns the process exit code.
    #[must_use]
    pub fn run(self, mode: OutputMode, rest: &[String], config: &ClientConfig) -> u8 {
        match self {
            Self::App => crate::app::run(mode, rest, config),
            Self::Version => crate::version::show(mode),
            Self::Completions => crate::completions::run(rest),
            Self::Config => crate::config::run(mode, rest, config),
            Self::Log => crate::logs::run(mode, rest),
            Self::Debug => crate::debug::run(mode, rest, config),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_groups_match_their_words() {
        assert_eq!(CommandGroup::from_word("app"), Some(CommandGroup::App));
        assert_eq!(
            CommandGroup::from_word("version"),
            Some(CommandGroup::Version)
        );
        assert_eq!(
            CommandGroup::from_word("completions"),
            Some(CommandGroup::Completions)
        );
        assert_eq!(
            CommandGroup::from_word("config"),
            Some(CommandGroup::Config)
        );
        assert_eq!(CommandGroup::from_word("log"), Some(CommandGroup::Log));
        assert_eq!(CommandGroup::from_word("debug"), Some(CommandGroup::Debug));
        assert_eq!(CommandGroup::from_word("state"), None);
        assert_eq!(CommandGroup::from_word("meta.version"), None);
    }
}
