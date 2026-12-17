//! Command groups of `opts-cli` that run locally, without a control server, modelled as data.
//!
//! The template groups are `app`, `debug`, `log`, `config` and `version`. `version` and
//! `completions` exist so far; the control-protocol methods stay one group that is sent to the
//! server (decision D1 of ISS-152). A word that names a local group is handled here before any
//! connection is made.

use crate::output::OutputMode;

/// A command group that is answered by the client itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandGroup {
    /// `opts-cli version`: the versions of this client, the protocol and the toolchain.
    Version,
    /// `opts-cli completions <shell>`: a shell completion script generated from the commands.
    Completions,
}

impl CommandGroup {
    /// Every local group, in the order the help lists them.
    pub const ALL: &'static [Self] = &[Self::Version, Self::Completions];

    /// The word on the command line that names the group.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Version => "version",
            Self::Completions => "completions",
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
    pub fn run(self, mode: OutputMode, rest: &[String]) -> u8 {
        match self {
            Self::Version => crate::version::show(mode),
            Self::Completions => crate::completions::run(rest),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_version_and_completions_are_local_groups() {
        assert_eq!(
            CommandGroup::from_word("version"),
            Some(CommandGroup::Version)
        );
        assert_eq!(
            CommandGroup::from_word("completions"),
            Some(CommandGroup::Completions)
        );
        assert_eq!(CommandGroup::from_word("state"), None);
        assert_eq!(CommandGroup::from_word("meta.version"), None);
    }
}
