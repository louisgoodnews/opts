//! Lightweight named timing spans (ISS-152 story D, std-only).
//!
//! Records how long a named operation took using [`std::time::Instant`]. Because `opts-debugging`
//! stays std-only (decision 0058 / D4), callers pass a sink closure or inspect the returned
//! [`TimingReport`] to forward it to `opts-logging`.

use std::time::{Duration, Instant};

/// Completed timing measurement for a named operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimingReport {
    /// Operation name passed to [`TimingSpan::start`].
    pub name: &'static str,
    /// Elapsed wall-clock duration.
    pub elapsed: Duration,
}

impl TimingReport {
    /// Formats the timing measurement as a single human-readable event line.
    #[must_use]
    pub fn format_line(&self) -> String {
        format!(
            "timing name={} elapsed_ms={:.3}",
            self.name,
            self.elapsed.as_secs_f64() * 1000.0
        )
    }
}

/// Active timing span started with [`TimingSpan::start`].
pub struct TimingSpan<'a> {
    name: &'static str,
    started: Instant,
    on_finish: Option<&'a mut dyn FnMut(&TimingReport)>,
}

impl<'a> TimingSpan<'a> {
    /// Starts a named span with no sink callback; call [`Self::finish`] to obtain the report.
    #[must_use]
    pub fn start(name: &'static str) -> Self {
        Self {
            name,
            started: Instant::now(),
            on_finish: None,
        }
    }

    /// Starts a named span that invokes `on_finish` when dropped or finished.
    #[must_use]
    pub fn with_sink(name: &'static str, on_finish: &'a mut dyn FnMut(&TimingReport)) -> Self {
        Self {
            name,
            started: Instant::now(),
            on_finish: Some(on_finish),
        }
    }

    /// Ends the span, notifies the sink if present, and returns the [`TimingReport`].
    #[must_use]
    pub fn finish(mut self) -> TimingReport {
        let report = TimingReport {
            name: self.name,
            elapsed: self.started.elapsed(),
        };
        if let Some(sink) = self.on_finish.take() {
            sink(&report);
        }
        report
    }
}

impl Drop for TimingSpan<'_> {
    fn drop(&mut self) {
        if let Some(sink) = self.on_finish.take() {
            let report = TimingReport {
                name: self.name,
                elapsed: self.started.elapsed(),
            };
            sink(&report);
        }
    }
}

/// Times `f` under `name`, forwarding the report to `on_finish`, and returns `f`'s result.
pub fn timed<T, F, S>(name: &'static str, mut on_finish: S, f: F) -> T
where
    F: FnOnce() -> T,
    S: FnMut(&TimingReport),
{
    let span = TimingSpan::with_sink(name, &mut on_finish);
    let out = f();
    let _ = span.finish();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finish_and_drop_emit_named_reports() {
        let report = TimingSpan::start("load_tile").finish();
        assert_eq!(report.name, "load_tile");
        assert!(report
            .format_line()
            .starts_with("timing name=load_tile elapsed_ms="));

        let mut seen = Vec::new();
        let value = timed("step_sim", |r| seen.push(r.name), || 42);
        assert_eq!(value, 42);
        assert_eq!(seen, vec!["step_sim"]);
    }
}
