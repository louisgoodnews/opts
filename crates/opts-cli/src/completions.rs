//! The `completions` command: a shell completion script for `opts-cli`, generated from the same
//! clap definition ([`crate::run::Cli`]) that parses the arguments, so the two cannot drift.
//!
//! The script is written to stdout as plain text whatever the output format is; it is not a
//! result document. Shells are named as `clap_complete::Shell` names them (`bash`, `zsh`, `fish`,
//! `elvish`, `powershell`).

use std::io::Write;

use clap::CommandFactory;
use clap_complete::{generate, Shell};

use crate::exit;
use crate::run::{out, Cli};

/// The binary name the script completes for.
pub const BIN_NAME: &str = "opts-cli";

/// Writes the completion script for `shell` into `buf`.
pub fn write_script(shell: Shell, buf: &mut dyn Write) {
    let mut cmd = Cli::command();
    generate(shell, &mut cmd, BIN_NAME, buf);
}

/// Returns the script for `shell` as text.
#[must_use]
pub fn script(shell: Shell) -> String {
    let mut buf = Vec::new();
    write_script(shell, &mut buf);
    String::from_utf8_lossy(&buf).into_owned()
}

/// Runs `opts-cli completions <shell>` with the words after the group name; returns the exit code.
/// A missing or unknown shell name is a usage error ([`exit::USAGE`]).
#[must_use]
pub fn show(args: &[String]) -> u8 {
    let Some(name) = args.first() else {
        errln!("completions needs a shell: one of bash, zsh, fish, elvish, powershell");
        return exit::USAGE;
    };
    let Ok(shell) = name.parse::<Shell>() else {
        errln!("unknown shell `{name}`: use bash, zsh, fish, elvish or powershell");
        return exit::USAGE;
    };
    out(script(shell).trim_end_matches('\n'));
    exit::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bash_and_zsh_scripts_name_the_binary() {
        for shell in [Shell::Bash, Shell::Zsh] {
            let text = script(shell);
            assert!(!text.is_empty(), "{shell:?} script is empty");
            assert!(text.contains(BIN_NAME), "{shell:?} script names no binary");
        }
    }

    #[test]
    fn a_missing_or_unknown_shell_is_a_usage_error() {
        assert_eq!(show(&[]), exit::USAGE);
        assert_eq!(show(&["tcsh".to_string()]), exit::USAGE);
    }
}
