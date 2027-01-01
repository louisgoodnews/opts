//! Integration tests for `opts-cli app` (OPTS-152 Story C, OPTS-192).

use std::net::TcpListener;
use std::process::{Command, Output};

fn run_app(args: &[&str]) -> Output {
    let free = TcpListener::bind(("127.0.0.1", 0))
        .expect("bind")
        .local_addr()
        .expect("addr")
        .port();
    Command::new(env!("CARGO_BIN_EXE_opts-cli"))
        .env_remove("OPTS_CLI_TOKEN")
        .args(["--port", &free.to_string()])
        .args(args)
        .output()
        .expect("run opts-cli")
}

#[test]
fn app_paths_prints_directories_in_human_and_json_formats() {
    let human = run_app(&["app", "paths"]);
    assert_eq!(human.status.code(), Some(0), "stderr: {:?}", human.stderr);
    let text = String::from_utf8(human.stdout).expect("utf-8");
    assert!(text.contains("log_dir: "));
    assert!(text.contains("crash_dir: "));

    let json = run_app(&["--format", "json", "app", "paths"]);
    assert_eq!(json.status.code(), Some(0), "stderr: {:?}", json.stderr);
    let doc: serde_json::Value = serde_json::from_slice(&json.stdout).expect("json");
    assert!(doc["result"]["data_dir"].is_string());
    assert!(doc["result"]["config_dir"].is_string());
}

#[test]
fn app_status_exits_with_connection_code_when_server_is_unreachable() {
    let out = run_app(&["--format", "json", "app", "status"]);
    assert_eq!(out.status.code(), Some(3), "stderr: {:?}", out.stderr);
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json");
    assert_eq!(doc["result"]["reachable"], false);
}

#[test]
fn app_rejects_unknown_subcommand_and_extra_args() {
    for args in [&["app", "restart"][..], &["app", "paths", "extra"][..]] {
        assert_eq!(run_app(args).status.code(), Some(2), "args: {args:?}");
    }
}
