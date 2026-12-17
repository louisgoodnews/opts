//! Command groups of `opts-cli` that run locally, without a control server, modelled as data.
//!
//! The template groups are `app`, `debug`, `log`, `config` and `version`. Only `version` exists
//! so far; the control-protocol methods stay one group that is sent to the server (decision D1 of
//! ISS-152). A word that names a local group is handled here before any connection is made.

use crate::output::OutputMode;

/// A command group that is answered by the client itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandGroup {
    /// `opts-cli version`: the versions of this client, the protocol and the toolchain.
    Version,
}

impl CommandGroup {
    /// The group a first command word names, or `None` when the word is a protocol method.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "version" => Some(Self::Version),
            _ => None,
        }
    }

    /// Runs the group's command and prints its result; returns the process exit code.
    #[must_use]
    pub fn run(self, mode: OutputMode) -> u8 {
        match self {
            Self::Version => crate::version::show(mode),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_version_is_a_local_group() {
        assert_eq!(
            CommandGroup::from_word("version"),
            Some(CommandGroup::Version)
        );
        assert_eq!(CommandGroup::from_word("state"), None);
        assert_eq!(CommandGroup::from_word("meta.version"), None);
    }
}
