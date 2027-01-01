//! Integration tests for `opts-cli debug dump` and `opts-cli debug check` (OPTS-192).

use std::process::{Command, Output};

fn run_debug(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_opts-cli"))
        .env_remove("OPTS_CLI_TOKEN")
        .args(args)
        .output()
        .expect("run opts-cli")
}

#[test]
fn debug_dump_outputs_snapshots_in_human_and_json_formats() {
    let human = run_debug(&["debug", "dump"]);
    assert_eq!(human.status.code(), Some(0), "stderr: {:?}", human.stderr);
    let text = String::from_utf8(human.stdout).expect("utf-8");
    assert!(text.contains("[build]"));
    assert!(text.contains("[client]"));

    let json = run_debug(&["--format", "json", "debug", "dump"]);
    assert_eq!(json.status.code(), Some(0), "stderr: {:?}", json.stderr);
    let doc: serde_json::Value = serde_json::from_slice(&json.stdout).expect("json");
    assert_eq!(
        doc["result"]["build"]["protocol_version"],
        opts_cli::protocol::PROTOCOL_VERSION
    );
    assert_eq!(doc["result"]["client"]["token_set"], false);
}

#[test]
fn debug_check_reports_pass_and_fails_on_invalid_port() {
    let ok = run_debug(&["--format", "json", "debug", "check"]);
    assert_eq!(ok.status.code(), Some(0), "stderr: {:?}", ok.stderr);
    let doc: serde_json::Value = serde_json::from_slice(&ok.stdout).expect("json");
    assert_eq!(doc["result"]["ok"], true);
    assert!(doc["result"]["checks"].is_array());

    let fail = run_debug(&["--port", "0", "--format", "json", "debug", "check"]);
    assert_eq!(fail.status.code(), Some(1), "stderr: {:?}", fail.stderr);
    let doc: serde_json::Value = serde_json::from_slice(&fail.stdout).expect("json");
    assert_eq!(doc["result"]["ok"], false);
}

#[test]
fn debug_dump_and_check_reject_extra_args() {
    for args in [
        &["debug", "dump", "extra"][..],
        &["debug", "check", "x"][..],
    ] {
        assert_eq!(run_debug(args).status.code(), Some(2), "args: {args:?}");
    }
}
