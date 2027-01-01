//! Integration tests for `opts-cli config` (OPTS-192): runs the binary with no control server
//! and checks human/JSON output, token redaction, and usage errors.

use std::net::TcpListener;
use std::process::{Command, Output};

fn run_config(args: &[&str], token: Option<&str>) -> Output {
    let free = TcpListener::bind(("127.0.0.1", 0))
        .expect("bind")
        .local_addr()
        .expect("addr")
        .port();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_opts-cli"));
    cmd.env_remove("OPTS_CLI_TOKEN")
        .args(["--port", &free.to_string()]);
    if let Some(tok) = token {
        cmd.env("OPTS_CLI_TOKEN", tok);
    }
    cmd.args(args).output().expect("run opts-cli")
}

#[test]
fn config_show_prints_settings_without_leaking_token() {
    let out = run_config(&["config", "show"], Some("super-secret-token"));
    assert_eq!(out.status.code(), Some(0), "stderr: {:?}", out.stderr);
    let text = String::from_utf8(out.stdout).expect("utf-8");
    assert!(text.contains("host: 127.0.0.1"));
    assert!(text.contains("token: set"));
    assert!(!text.contains("super-secret-token"));
}

#[test]
fn config_bare_and_json_return_one_result_document() {
    let out = run_config(&["--format", "json", "config"], None);
    assert_eq!(out.status.code(), Some(0), "stderr: {:?}", out.stderr);
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json");
    assert_eq!(doc["result"]["host"], "127.0.0.1");
    assert_eq!(doc["result"]["token"], "not set");
    assert_eq!(
        doc["result"]["protocol_version"],
        opts_cli::protocol::PROTOCOL_VERSION
    );
}

#[test]
fn config_rejects_unknown_subcommand_and_extra_args() {
    for args in [&["config", "edit"][..], &["config", "show", "extra"][..]] {
        let out = run_config(args, None);
        assert_eq!(out.status.code(), Some(2), "args: {args:?}");
    }
}
