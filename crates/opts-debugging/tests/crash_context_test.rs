//! Integration tests for `CrashContext` redacted config and report sink callbacks.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use opts_debugging::crash::{write_panic_report, CrashContext, PanicSite};

fn scratch_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("crash-context")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn redacted_config_entries_hide_secrets_in_crash_report() {
    let dir = scratch_dir("redacted-config");
    let context = CrashContext::new("1.0.0").with_config(&[
        ("map".to_owned(), "grundorf".to_owned()),
        ("api_token".to_owned(), "secret123".to_owned()),
    ]);
    let site = PanicSite {
        message: "m",
        file: "f.rs",
        line: 1,
        column: 1,
    };
    let path = write_panic_report(&dir, &context, &site).expect("report is written");
    let text = std::fs::read_to_string(path).expect("report is readable");
    assert!(text.contains("    map = grundorf\n"));
    assert!(text.contains("    api_token = [redacted]\n"));
    assert!(!text.contains("secret123"));
}

#[test]
fn report_sink_receives_summary_notification() {
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink_buf = Arc::clone(&seen);
    let context = CrashContext::new("1.0.0").with_report_sink(Arc::new(move |msg| {
        sink_buf.lock().expect("lock").push(msg.to_owned());
    }));
    context.notify_report("crash report written to test.txt");
    assert_eq!(
        seen.lock().expect("lock").as_slice(),
        ["crash report written to test.txt"]
    );
}
