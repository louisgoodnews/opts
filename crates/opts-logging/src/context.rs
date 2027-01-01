//! Span helpers that carry request or command context IDs into every nested log event
//! (OPTS-152 story L).

use tracing::Span;

/// Creates an `INFO`-level span tagged with a `context_id` field.
///
/// Every event emitted while the returned span is entered inherits `context_id` in structured
/// text and JSON outputs.
#[must_use]
pub fn context_span(context_id: &str) -> Span {
    tracing::info_span!("opts.context", context_id = %context_id)
}

/// Runs `f` inside a [`context_span`] tagged with `context_id`.
pub fn with_context_id<T, F>(context_id: &str, f: F) -> T
where
    F: FnOnce() -> T,
{
    let span = context_span(context_id);
    let _enter = span.enter();
    f()
}
