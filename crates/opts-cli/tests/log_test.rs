//! Integration tests for `opts-cli log tail` (OPTS-192).
//! Uses `CARGO_TARGET_TMPDIR`, not the system temp folder (CLAUDE.md section 3).

use std::path::PathBuf;
use std::process::{Command, Output};

fn scratch_file(name: &str, contents: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("log-group-tests");
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    let path = dir.join(name);
    std::fs::write(&path, contents).expect("write log file");
    path
}

fn run_log(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_opts-cli"))
        .args(args)
        .output()
        .expect("run opts-cli")
}

#[test]
fn log_tail_prints_requested_lines_in_human_and_json_formats() {
    let path = scratch_file("sample.log", "line1\nline2\nline3\nline4\n");
    let p = path.to_str().expect("utf-8 path");

    let human = run_log(&["log", "tail", p, "2"]);
    assert_eq!(human.status.code(), Some(0), "stderr: {:?}", human.stderr);
    assert_eq!(String::from_utf8(human.stdout).unwrap(), "line3\nline4\n");

    let json = run_log(&["--format", "json", "log", "tail", p, "2"]);
    assert_eq!(json.status.code(), Some(0), "stderr: {:?}", json.stderr);
    let doc: serde_json::Value = serde_json::from_slice(&json.stdout).expect("json");
    assert_eq!(
        doc["result"]["lines"],
        serde_json::json!(["line3", "line4"])
    );
}

#[test]
fn log_tail_errors_have_expected_exit_codes() {
    let missing = run_log(&["log", "tail", "/no/such/opts-test.log"]);
    assert_eq!(missing.status.code(), Some(1));

    let bad_count = run_log(&["log", "tail", "x.log", "nope"]);
    assert_eq!(bad_count.status.code(), Some(2));

    let unknown = run_log(&["log", "level"]);
    assert_eq!(unknown.status.code(), Some(2));
}
