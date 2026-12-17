//! Integration test of `--dry-run`: the built binary prints the request of every command of the
//! table and exits 0 without connecting to anything. The control server is a listener that never
//! accepts: a connection made to it would stay in its backlog, which the test checks at the end.

use std::io::Write;
use std::net::TcpListener;
use std::process::{Command, Stdio};

use serde_json::Value;

#[path = "dry_run_test/args.rs"]
mod args;
use args::{dry_args, dry_runnable, run, silent_server};

#[test]
fn every_command_is_a_json_dry_run_that_connects_to_nothing() {
    let server = silent_server();
    let port = server.local_addr().expect("addr").port();
    let mut checked = 0;
    for spec in dry_runnable() {
        let out = run(port, &dry_args(spec, "json"));
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}: stderr {:?}",
            spec.method,
            String::from_utf8_lossy(&out.stderr)
        );
        let doc: Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{}: stdout is not one JSON document: {e}", spec.method));
        let req = &doc["dry_run"];
        assert_eq!(req["method"], spec.method);
        assert_eq!(req["side_effects"], spec.has_side_effects());
        assert_eq!(req["sent"], false);
        checked += 1;
    }
    assert_eq!(checked, dry_runnable().count());
    assert!(
        server.accept().is_err(),
        "a dry run must not connect to the server"
    );
}

#[test]
fn every_command_names_its_method_in_human_format() {
    let server = silent_server();
    let port = server.local_addr().expect("addr").port();
    for spec in dry_runnable() {
        let out = run(port, &dry_args(spec, "human"));
        assert_eq!(out.status.code(), Some(0), "{}", spec.method);
        let text = String::from_utf8(out.stdout).expect("utf-8");
        assert!(
            text.starts_with(&format!("dry run, not sent: {} ", spec.method)),
            "{}: {text}",
            spec.method
        );
    }
    assert!(server.accept().is_err());
}

#[test]
fn a_dry_run_succeeds_where_nothing_listens() {
    let free = TcpListener::bind(("127.0.0.1", 0))
        .expect("bind")
        .local_addr()
        .expect("addr")
        .port();
    let out = run(free, &["--dry-run".into(), "sim.pause".into()]);
    assert_eq!(out.status.code(), Some(0), "stderr: {:?}", out.stderr);
    // Without the flag the same call cannot connect and exits with the connection code.
    let plain = run(free, &["sim.pause".into()]);
    assert_eq!(plain.status.code(), Some(3));
}

#[test]
fn a_batch_dry_run_prints_every_request_without_connecting() {
    let server = silent_server();
    let port = server.local_addr().expect("addr").port();
    let mut child = Command::new(env!("CARGO_BIN_EXE_opts-cli"))
        .args([
            "--port",
            &port.to_string(),
            "--dry-run",
            "--format",
            "json",
            "batch",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(
            br#"[{"method":"sim.pause"},{"method":"state"},{"method":"auth","params":{"token":"hunter2"}}]"#,
        )
        .expect("write stdin");
    let out = child.wait_with_output().expect("wait");
    assert_eq!(out.status.code(), Some(0));
    let doc: Value = serde_json::from_slice(&out.stdout).expect("json");
    assert_eq!(doc["dry_run"][0]["method"], "sim.pause");
    assert_eq!(doc["dry_run"][1]["side_effects"], false);
    assert_eq!(doc["dry_run"][2]["params"]["token"], "<redacted>");
    assert!(!String::from_utf8_lossy(&out.stdout).contains("hunter2"));
    assert!(server.accept().is_err());
}

#[test]
fn a_repl_cannot_be_a_dry_run() {
    let out = run(1, &["--dry-run".into(), "repl".into()]);
    assert_eq!(out.status.code(), Some(2));
}
