//! Integration test of `opts-cli version`: the binary runs with no control server and prints the
//! versions in both output formats.

use std::net::TcpListener;
use std::process::{Command, Output};

/// Runs the built `opts-cli` binary with the given arguments, on a port nothing listens on.
fn run_version(args: &[&str]) -> Output {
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
fn version_prints_the_versions_in_human_format_without_a_server() {
    let out = run_version(&["version"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {:?}", out.stderr);
    let text = String::from_utf8(out.stdout).expect("utf-8");
    assert!(text.contains(&format!("opts_cli: {}", env!("CARGO_PKG_VERSION"))));
    assert!(text.contains("protocol_version: "));
    assert!(text.contains("rust_version: "));
}

#[test]
fn version_in_json_format_is_one_result_document() {
    for args in [
        &["--format", "json", "version"][..],
        &["--json", "version"][..],
    ] {
        let out = run_version(args);
        assert_eq!(out.status.code(), Some(0), "stderr: {:?}", out.stderr);
        let doc: serde_json::Value =
            serde_json::from_slice(&out.stdout).expect("one JSON document");
        let result = &doc["result"];
        assert_eq!(result["opts_cli"], env!("CARGO_PKG_VERSION"));
        assert_eq!(
            result["protocol_version"],
            opts_cli::protocol::PROTOCOL_VERSION
        );
        assert!(result["rust_version"].is_string());
        assert_eq!(doc.as_object().map(serde_json::Map::len), Some(1));
    }
}
