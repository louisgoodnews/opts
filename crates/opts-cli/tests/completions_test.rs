//! Integration test of `opts-cli completions <shell>`: the binary prints a completion script for
//! bash and zsh with no control server, and a missing or unknown shell is a usage error.

use std::process::{Command, Output};

/// Runs the built `opts-cli` binary with the given arguments.
fn run_completions(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_opts-cli"))
        .args(["completions"])
        .args(args)
        .output()
        .expect("run opts-cli")
}

#[test]
fn bash_and_zsh_scripts_are_printed_with_exit_zero() {
    for shell in ["bash", "zsh"] {
        let out = run_completions(&[shell]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{shell} stderr: {:?}",
            out.stderr
        );
        let text = String::from_utf8(out.stdout).expect("utf-8");
        assert!(!text.is_empty(), "{shell} script is empty");
        assert!(
            text.contains("opts-cli"),
            "{shell} script does not name the binary"
        );
        assert!(
            text.contains("version"),
            "{shell} script lacks the version word"
        );
        assert!(
            text.contains("input.key"),
            "{shell} script lacks a protocol method"
        );
    }
}

#[test]
fn an_unknown_or_missing_shell_is_a_usage_error() {
    // Only bash and zsh are supported; fish is a real shell that this command does not offer.
    for args in [
        &["fish"][..],
        &["nope"][..],
        &[][..],
        &["bash", "extra"][..],
    ] {
        let out = run_completions(args);
        assert_eq!(out.status.code(), Some(2), "args {args:?}");
        assert!(out.stdout.is_empty(), "args {args:?} printed to stdout");
        let err = String::from_utf8(out.stderr).expect("utf-8");
        assert!(
            err.contains("usage: opts-cli completions"),
            "args {args:?}: {err}"
        );
    }
}
