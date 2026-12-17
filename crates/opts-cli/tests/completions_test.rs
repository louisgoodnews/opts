//! Integration test of `opts-cli completions <shell>`: the binary runs with no control server and
//! prints a completion script for bash and zsh, and a usage error for a missing or unknown shell.

use std::net::TcpListener;
use std::process::{Command, Output};

/// Runs the built `opts-cli` binary with the given arguments, on a port nothing listens on.
fn run_opts_cli(args: &[&str]) -> Output {
    let free = TcpListener::bind(("127.0.0.1", 0))
        .expect("bind")
        .local_addr()
        .expect("addr")
        .port();
    Command::new(env!("CARGO_BIN_EXE_opts-cli"))
        .args(["--port", &free.to_string()])
        .args(args)
        .output()
        .expect("run opts-cli")
}

#[test]
fn completions_for_bash_and_zsh_generate_without_error() {
    for shell in ["bash", "zsh"] {
        let out = run_opts_cli(&["completions", shell]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{shell}: stderr {:?}",
            out.stderr
        );
        let text = String::from_utf8(out.stdout).expect("utf-8");
        assert!(!text.trim().is_empty(), "{shell}: empty script");
        assert!(
            text.contains("opts-cli"),
            "{shell}: script does not name the binary"
        );
        assert!(
            text.contains("--format"),
            "{shell}: script misses the --format flag"
        );
    }
}

#[test]
fn completions_without_a_known_shell_is_a_usage_error() {
    for args in [&["completions"][..], &["completions", "tcsh"][..]] {
        let out = run_opts_cli(args);
        assert_eq!(out.status.code(), Some(2), "args {args:?}");
        assert!(
            out.stdout.is_empty(),
            "args {args:?}: script printed on error"
        );
    }
}
