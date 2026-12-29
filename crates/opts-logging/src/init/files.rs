//! Builds the file layers and per-subsystem log files of `init`.

use super::*;

pub(super) fn build_file_layers(
    config: &LogConfig,
    spec: &LevelSpec,
    layers: &mut Vec<Box<dyn Layer<Registry> + Send + Sync>>,
    worker_guards: &mut Vec<tracing_appender::non_blocking::WorkerGuard>,
) -> LogResult<()> {
    let dir = &config.files.directory;
    if !dir.exists() {
        fs::create_dir_all(dir).map_err(|e| LogError::DirectoryCreation {
            path: dir.clone(),
            source: e,
        })?;
    }

    let _ = apply_retention(dir, &config.files.retention);
    install_panic_hook(dir);

    let (agg_writer, agg_guard) = make_non_blocking_writer(dir, "opts.log", config.files.rotation);
    worker_guards.push(agg_guard);

    let agg_filter = spec.targets();
    match config.format {
        LogFormat::Json => {
            let layer = tracing_subscriber::fmt::layer()
                .json()
                .with_writer(agg_writer)
                .with_filter(agg_filter);
            layers.push(Box::new(layer));
        }
        LogFormat::Text => {
            let layer = tracing_subscriber::fmt::layer()
                .event_format(FileTextFormatter)
                .with_writer(agg_writer)
                .with_filter(agg_filter);
            layers.push(Box::new(layer));
        }
    }

    if config.files.per_subsystem {
        build_subsystem_files(config, spec, dir, layers, worker_guards);
    }
    Ok(())
}

pub(super) fn build_subsystem_files(
    config: &LogConfig,
    spec: &LevelSpec,
    dir: &std::path::Path,
    layers: &mut Vec<Box<dyn Layer<Registry> + Send + Sync>>,
    worker_guards: &mut Vec<tracing_appender::non_blocking::WorkerGuard>,
) {
    for route in SUBSYSTEM_ROUTES {
        let (writer, guard) = make_non_blocking_writer(dir, route.file_name, config.files.rotation);
        worker_guards.push(guard);
        let sub_filter = build_subsystem_filter(route, spec);
        match config.format {
            LogFormat::Json => {
                let layer = tracing_subscriber::fmt::layer()
                    .json()
                    .with_writer(writer)
                    .with_filter(sub_filter);
                layers.push(Box::new(layer));
            }
            LogFormat::Text => {
                let layer = tracing_subscriber::fmt::layer()
                    .event_format(FileTextFormatter)
                    .with_writer(writer)
                    .with_filter(sub_filter);
                layers.push(Box::new(layer));
            }
        }
    }
}

fn make_non_blocking_writer(
    dir: &std::path::Path,
    file_name: &str,
    rotation: RotationPolicy,
) -> (
    tracing_appender::non_blocking::NonBlocking,
    tracing_appender::non_blocking::WorkerGuard,
) {
    match rotation {
        RotationPolicy::Daily => {
            tracing_appender::non_blocking(tracing_appender::rolling::daily(dir, file_name))
        }
        RotationPolicy::Hourly => {
            tracing_appender::non_blocking(tracing_appender::rolling::hourly(dir, file_name))
        }
        RotationPolicy::Size { max_bytes } => {
            match crate::size_writer::SizeRollingWriter::new(dir, file_name, max_bytes) {
                Ok(writer) => tracing_appender::non_blocking(writer),
                Err(_) => {
                    tracing_appender::non_blocking(tracing_appender::rolling::never(dir, file_name))
                }
            }
        }
        RotationPolicy::Never => {
            tracing_appender::non_blocking(tracing_appender::rolling::never(dir, file_name))
        }
    }
}
