//! Crash report tests: the builder, the redaction rule and the file writer.
//!
//! None of these tests installs the panic hook, so the test process keeps its own hook.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use opts_debugging::crash::{
    build_report, redact_args, write_panic_report, CrashContext, PanicSite, RecentLines,
    ReportInput,
};

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_string()).collect()
}

fn scratch_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("crash-report")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn the_report_holds_every_field_for_a_given_panic() {
    let argv = args(&["/opt/bin/opts-game", "--map", "town"]);
    let recent = vec!["loaded map".to_string(), "spawned bus".to_string()];
    let input = ReportInput {
        unix_time: 1_800_000_000,
        pid: 4242,
        version: "1.2.3",
        site: PanicSite {
            message: "lane count is zero",
            file: "src/road.rs",
            line: 17,
            column: 9,
        },
        args: &argv,
        backtrace: "0: frame_one\n1: frame_two",
        recent: &recent,
        config: &[],
    };
    let text = build_report(&input);
    assert!(text.starts_with("opts-debugging crash report\n"));
    assert!(text.contains("format: 1\n"));
    assert!(text.contains("time (unix seconds): 1800000000\n"));
    assert!(text.contains("process id: 4242\n"));
    assert!(text.contains("version: 1.2.3\n"));
    assert!(text.contains("message: lane count is zero\n"));
    assert!(text.contains("location: src/road.rs:17:9\n"));
    assert!(text.contains("command line: opts-game --map town\n"));
    assert!(text.contains("backtrace:\n    0: frame_one\n    1: frame_two\n"));
    assert!(text.contains("recent log lines (oldest first):\n    loaded map\n    spawned bus\n"));
}

#[test]
fn a_secret_flag_value_is_redacted_and_the_program_path_is_shortened() {
    let argv = args(&[
        "/home/someone/bin/opts-game",
        "--api-token",
        "abc123",
        "--password=hunter2",
        "--map",
        "town",
        "--session-key",
        "--verbose",
    ]);
    let redacted = redact_args(&argv);
    assert_eq!(
        redacted,
        args(&[
            "opts-game",
            "--api-token",
            "[redacted]",
            "--password=[redacted]",
            "--map",
            "town",
            "--session-key",
            "--verbose",
        ])
    );
    assert!(!redacted.join(" ").contains("hunter2"));
    assert!(!redacted.join(" ").contains("/home/someone"));
}

#[test]
fn the_writer_creates_a_named_report_file_with_the_fields() {
    let dir = scratch_dir("writes-file");
    let context = CrashContext::new("9.9.9");
    let site = PanicSite {
        message: "boom",
        file: "src/lib.rs",
        line: 3,
        column: 5,
    };
    let path = write_panic_report(&dir, &context, &site).expect("report is written");
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    assert!(name.starts_with("opts-crash-"), "name was {name}");
    assert!(name.ends_with(".txt"), "name was {name}");
    let text = std::fs::read_to_string(&path).expect("report is readable");
    assert!(text.contains("version: 9.9.9\n"));
    assert!(text.contains("message: boom\n"));
    assert!(text.contains("location: src/lib.rs:3:5\n"));
}

#[test]
fn recent_lines_from_the_shared_buffer_reach_the_report() {
    let dir = scratch_dir("shared-buffer");
    let mut lines = RecentLines::new();
    lines.push("first");
    lines.push("second");
    let context = CrashContext::new("1.0.0").with_recent_lines(Arc::new(Mutex::new(lines)));
    let site = PanicSite {
        message: "m",
        file: "f.rs",
        line: 1,
        column: 1,
    };
    let path = write_panic_report(&dir, &context, &site).expect("report is written");
    let text = std::fs::read_to_string(path).expect("report is readable");
    assert!(text.contains("    first\n    second\n"));
}

#[test]
fn a_report_that_cannot_be_written_returns_an_error_without_panicking() {
    let base = scratch_dir("blocked");
    std::fs::create_dir_all(&base).expect("base directory");
    let blocker = base.join("regular-file");
    std::fs::write(&blocker, b"not a directory").expect("blocker file");
    let context = CrashContext::new("1.0.0");
    let site = PanicSite {
        message: "m",
        file: "f.rs",
        line: 1,
        column: 1,
    };
    let result = write_panic_report(&blocker.join("reports"), &context, &site);
    assert!(result.is_err());
}
