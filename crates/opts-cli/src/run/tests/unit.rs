//! Unit tests for `super` (`run.rs`).

use super::execute::execute;
use super::method::{apply_cli_defaults, split_method};
use super::*;

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn spaced_command_names_resolve_to_dotted_methods() {
    let w = words(&["trace", "set", "full"]);
    let (m, rest) = split_method(&w).expect("method");
    assert_eq!((m.as_str(), rest), ("trace.set", &w[2..]));
    let w = words(&["state"]);
    assert_eq!(split_method(&w).expect("method").0, "state");
    let w = words(&["capture", "record", "start", "--fps", "15"]);
    let (m, rest) = split_method(&w).expect("method");
    assert_eq!((m.as_str(), rest.len()), ("capture.record.start", 2));
    let w = words(&["no", "such", "thing"]);
    assert_eq!(split_method(&w).expect("method").0, "no");
}

#[test]
fn a_cli_recording_defaults_to_30_seconds() {
    let mut p = serde_json::Value::Null;
    apply_cli_defaults("capture.record.start", &mut p);
    assert_eq!(p["duration_ms"], 30_000);
    let mut p = serde_json::json!({"duration_ms": 5000});
    apply_cli_defaults("capture.record.start", &mut p);
    assert_eq!(p["duration_ms"], 5000);
    let mut p = serde_json::Value::Null;
    apply_cli_defaults("state", &mut p);
    assert!(p.is_null());
}

fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
    let mut v = vec!["opts-cli"];
    v.extend_from_slice(args);
    Cli::try_parse_from(v)
}

#[test]
fn format_flag_and_json_alias_select_the_same_output() {
    let human = parse(&["--format", "human", "state"]).expect("parse");
    assert_eq!(human.mode(), OutputMode::Human);
    let json = parse(&["--format", "json", "state"]).expect("parse");
    assert_eq!(json.mode(), OutputMode::Json);
    let alias = parse(&["--json", "state"]).expect("parse");
    assert_eq!(alias.mode(), OutputMode::Json);
    assert_eq!(
        alias.format, None,
        "--json is an alias, not a second format"
    );
    let quiet = parse(&["--format", "human", "--quiet", "state"]).expect("parse");
    assert_eq!(quiet.mode(), OutputMode::Quiet);
}

#[test]
fn an_unknown_format_is_a_usage_error_and_json_conflicts_with_format() {
    assert!(parse(&["--format", "xml", "state"]).is_err());
    assert!(parse(&["--json", "--format", "json", "state"]).is_err());
    assert!(parse(&["--json", "--format", "human", "state"]).is_err());
}

#[test]
fn missing_command_and_bad_arguments_exit_with_the_usage_code() {
    let cli = parse(&[]).expect("parse");
    assert_eq!(run(&cli), crate::exit::USAGE);
    let mut c = Client::new(ClientConfig {
        host: "127.0.0.1".into(),
        port: 1,
        token: None,
        timeout: Duration::from_millis(50),
    });
    assert_eq!(
        execute(&mut c, OutputMode::Quiet, &words(&["sim.step", "--bogus"])),
        crate::exit::USAGE
    );
}

#[test]
fn dry_run_is_a_global_flag_before_the_command() {
    let on = parse(&["--dry-run", "capture", "burst", "3"]).expect("parse");
    assert!(on.dry_run);
    assert_eq!(on.words, ["capture", "burst", "3"]);
    assert!(!parse(&["state"]).expect("parse").dry_run);
}
