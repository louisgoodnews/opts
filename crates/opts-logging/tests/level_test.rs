//! Level settings: plain levels and per-target directive lists in `OPTS_LOG_LEVEL`.

use opts_logging::config::{LevelSpec, LogConfig};
use opts_logging::error::LogError;
use std::sync::Mutex;
use tracing::level_filters::LevelFilter;

/// Serialises the tests that set `OPTS_LOG_LEVEL` (the test harness runs them in parallel).
static ENV_LOCK: Mutex<()> = Mutex::new(());

fn env_guard() -> std::sync::MutexGuard<'static, ()> {
    ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// A directive list in OPTS_LOG_LEVEL must give DEBUG for `opts_bevy::control` and INFO elsewhere.
#[test]
fn level_env_directive_list_applies_per_target() {
    let _env = env_guard();
    std::env::set_var("OPTS_LOG_LEVEL", "info,opts_bevy::control=debug");
    let loaded = LogConfig::from_env();
    std::env::remove_var("OPTS_LOG_LEVEL");

    let config = loaded.expect("a directive list is a valid OPTS_LOG_LEVEL");
    let spec = config.level_spec().expect("the directive list parses");
    assert_eq!(spec.level_for("opts_bevy::control"), LevelFilter::DEBUG);
    assert_eq!(spec.level_for("opts_bevy::control::ai"), LevelFilter::DEBUG);
    assert_eq!(spec.level_for("opts_bevy::physics"), LevelFilter::INFO);
    assert_eq!(spec.level_for("opts_core"), LevelFilter::INFO);
}

/// A bad OPTS_LOG_LEVEL is an error at start that names the variable and the value.
#[test]
fn level_env_bad_value_is_rejected_loudly() {
    let _env = env_guard();
    std::env::set_var("OPTS_LOG_LEVEL", "info,opts_bevy::control=loud");
    let result = LogConfig::from_env();
    std::env::remove_var("OPTS_LOG_LEVEL");

    match result {
        Err(LogError::InvalidConfig(msg)) => {
            assert!(msg.contains("OPTS_LOG_LEVEL"), "message: {msg}");
            assert!(msg.contains("loud"), "message: {msg}");
        }
        other => panic!("expected an invalid config error, got {other:?}"),
    }
}

/// Plain level values keep working as before.
#[test]
fn plain_levels_still_parse() {
    let cases = [
        ("info", LevelFilter::INFO),
        ("debug", LevelFilter::DEBUG),
        ("trace", LevelFilter::TRACE),
        ("warn", LevelFilter::WARN),
        ("error", LevelFilter::ERROR),
        ("off", LevelFilter::OFF),
    ];
    for (text, expected) in cases {
        let spec = LevelSpec::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
        assert_eq!(spec.default, expected, "default for {text}");
        assert!(spec.targets.is_empty(), "no directives for {text}");
    }
}

/// The subsystem file keeps a directive that falls under its prefix, so `opts-bevy.log` gets the
/// DEBUG lines of `opts_bevy::control`, and drops what the setting does not allow.
#[test]
fn subsystem_file_filter_keeps_the_directive() {
    let spec = LevelSpec::parse("info,opts_bevy::control=debug").expect("valid directive list");
    let route = spec.route_filter(&["opts_bevy"]);
    assert!(route.would_enable("opts_bevy::control", &tracing::Level::DEBUG));
    assert!(!route.would_enable("opts_bevy::physics", &tracing::Level::DEBUG));
    assert!(route.would_enable("opts_bevy::physics", &tracing::Level::INFO));
    assert!(!route.would_enable("opts_core", &tracing::Level::INFO));
}
