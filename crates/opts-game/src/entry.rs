//! Process entry of the game: command line, logging, scene trace and the end of the process.
//!
//! Every binary that starts the game calls [`run`], so the start-up order and the exit workaround
//! exist once.

use crate::{build_app, CliArgs};

/// Parses the command line, starts logging and the scene trace, runs the game until the window
/// closes, then ends the process. Does not return.
pub fn run() {
    let args = CliArgs::parse_args();
    let mut config = opts_logging::LogConfig::from_env().unwrap_or_else(|e| fail_start(&e));
    if let Some(ref lvl) = args.log_level {
        config
            .set_level_from("--log-level", lvl)
            .unwrap_or_else(|e| fail_start(&e));
    }
    if let Some(ref dir) = args.log_file {
        config.files.directory = dir.clone();
    }
    // Scene trace files go next to the logs (`--trace-scene` switches the mode on for this run).
    opts_bevy::scene_trace::set_directory(config.files.directory.join("trace"));
    if let Some(text) = args.trace_scene.as_deref() {
        match opts_bevy::scene_trace::Mode::parse(text) {
            Some(mode) => {
                opts_bevy::scene_trace::set_mode(mode);
            }
            None => eprintln!("--trace-scene: `{text}` is not off, summary or full"),
        }
    }
    let _guard = opts_logging::init(config.clone()).ok();
    install_crash_hook(&config, &args);

    tracing::info!("OPTS application starting up");
    build_app(args).run();
    tracing::info!("OPTS application exited cleanly");
    drop(_guard);
    end_process();
}

/// Builds the crash-report context and installs `opts-debugging`'s panic hook on top of
/// `opts-logging`'s `panics.log` hook so both reports are written on a panic.
fn install_crash_hook(config: &opts_logging::LogConfig, args: &CliArgs) {
    let crash_dir = crash_directory(&config.files.directory);
    let context = build_crash_context(config, args);
    opts_debugging::crash::install_panic_hook(&crash_dir, context);
}

/// Derives the crash-report directory alongside the log directory (`<data_dir>/crashes`).
fn crash_directory(log_dir: &std::path::Path) -> std::path::PathBuf {
    log_dir
        .parent()
        .map_or_else(|| log_dir.join("crashes"), |parent| parent.join("crashes"))
}

/// Creates the redacted `CrashContext` with a sink forwarding a summary to `tracing::error!`.
fn build_crash_context(
    config: &opts_logging::LogConfig,
    args: &CliArgs,
) -> opts_debugging::crash::CrashContext {
    let entries = vec![
        ("log_level".to_owned(), config.level.clone()),
        (
            "log_dir".to_owned(),
            config.files.directory.display().to_string(),
        ),
        (
            "trace_scene".to_owned(),
            args.trace_scene.clone().unwrap_or_else(|| "off".to_owned()),
        ),
        (
            "cli_port".to_owned(),
            args.cli_port
                .map_or_else(|| "off".to_owned(), |p| p.to_string()),
        ),
    ];
    opts_debugging::crash::CrashContext::new(env!("CARGO_PKG_VERSION"))
        .with_config(&entries)
        .with_report_sink(std::sync::Arc::new(|summary| {
            tracing::error!(target: "opts_debugging::crash", "{summary}");
        }))
}

/// Reports a logging setting that does not parse and ends the process before the game starts.
fn fail_start(error: &opts_logging::LogError) -> ! {
    eprintln!("opts: {error}");
    std::process::exit(2);
}

/// Ends the process once the app has shut down cleanly (settings saved, logs flushed) without
/// running the C exit handlers: the render pipelines' background compile tasks may still be
/// inside the GPU driver, and the driver's own exit handlers tore it down under them (a SIGSEGV
/// in `libnvidia-glcore` after `exited cleanly`, seen 2026-10-26 after a map reload).
// `unsafe_code` is denied workspace-wide; this is the only `unsafe` of the start-up path, so the exception is local.
#[allow(unsafe_code)]
fn end_process() {
    #[cfg(unix)]
    // SAFETY: `_exit` ends the process at once; nothing runs after it and no Rust state is left
    // half-updated (the app and the log guard are dropped above).
    unsafe {
        libc::_exit(0)
    }
}
