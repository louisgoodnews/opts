//! Escapes: a `..` that climbs above the install root is rejected (never clamped), no file outside
//! the install is read through one, and each rejection emits the `opts_omsi_reader::escape` event.

use opts_omsi_reader::{escapes, find_file, read_resolved, ReadError};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tracing::field::{Field, Visit};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::layer::{Context, SubscriberExt};
use tracing_subscriber::Layer;

/// `<name>/install/Sceneryobjects/Foo/Bar.sco`, plus `<name>/secret.txt` outside the install root.
/// Returns the install root.
fn tree(name: &str) -> PathBuf {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("omsi_escape_{name}"));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("install");
    std::fs::create_dir_all(root.join("Sceneryobjects/Foo")).unwrap();
    std::fs::write(root.join("Sceneryobjects/Foo/Bar.sco"), b"payload").unwrap();
    std::fs::write(base.join("secret.txt"), b"outside").unwrap();
    root
}

/// One captured event: target, level and its recorded fields.
#[derive(Debug, Clone)]
struct Captured {
    target: String,
    level: Level,
    fields: Vec<(String, String)>,
}

#[derive(Default)]
struct Fields(Vec<(String, String)>);

impl Visit for Fields {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        self.0
            .push((field.name().to_string(), format!("{value:?}")));
    }
    fn record_str(&mut self, field: &Field, value: &str) {
        self.0.push((field.name().to_string(), value.to_string()));
    }
}

/// Collects every event into a shared vector.
struct Capture(Arc<Mutex<Vec<Captured>>>);

impl<S: Subscriber> Layer<S> for Capture {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let mut fields = Fields::default();
        event.record(&mut fields);
        self.0.lock().unwrap().push(Captured {
            target: event.metadata().target().to_string(),
            level: *event.metadata().level(),
            fields: fields.0,
        });
    }
}

/// Runs `f` with a capturing subscriber on this thread and returns what it logged.
fn capture<T>(f: impl FnOnce() -> T) -> (T, Vec<Captured>) {
    let events = Arc::new(Mutex::new(Vec::new()));
    let sub = tracing_subscriber::registry().with(Capture(events.clone()));
    let out = tracing::subscriber::with_default(sub, f);
    let got = events.lock().unwrap().clone();
    (out, got)
}

fn escape_events(events: &[Captured]) -> Vec<&Captured> {
    events
        .iter()
        .filter(|e| e.target == "opts_omsi_reader::escape")
        .collect()
}

fn field<'a>(event: &'a Captured, name: &str) -> Option<&'a str> {
    event
        .fields
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

#[test]
fn dotdot_that_stays_inside_the_root_resolves() {
    let root = tree("inside");
    let (found, events) = capture(|| find_file(&root, "Sceneryobjects/Foo/../Foo/Bar.sco"));
    assert!(found
        .expect("inside `..` resolves")
        .ends_with("Sceneryobjects/Foo/Bar.sco"));
    assert!(escape_events(&events).is_empty(), "no escape, no event");
    assert_eq!(
        read_resolved(&root, "sceneryobjects\\x\\..\\foo\\bar.SCO").unwrap(),
        b"payload"
    );
}

#[test]
fn a_climb_above_the_root_is_an_escape_not_a_clamp() {
    let root = tree("reason");
    assert!(escapes("../secret.txt"));
    assert!(escapes("Sceneryobjects/../../secret.txt"));
    assert!(!escapes("Sceneryobjects/../Sceneryobjects/Foo/Bar.sco"));
    // Clamping would name `install/Sceneryobjects/Foo/Bar.sco`, which exists; it must be rejected.
    assert!(find_file(&root, "../install/Sceneryobjects/Foo/Bar.sco").is_none());
    assert!(matches!(
        read_resolved(&root, "../install/Sceneryobjects/Foo/Bar.sco"),
        Err(ReadError::Escape(_))
    ));
}

#[test]
fn a_file_outside_the_root_is_never_read_through_an_escape() {
    let root = tree("outside");
    for rel in [
        "../secret.txt",
        "..\\secret.txt",
        "Sceneryobjects/../../secret.txt",
    ] {
        let (result, _) = capture(|| read_resolved(&root, rel));
        assert!(
            matches!(result, Err(ReadError::Escape(_))),
            "{rel} must be rejected, got {result:?}"
        );
        assert!(find_file(&root, rel).is_none(), "{rel} must not resolve");
    }
}

#[test]
fn a_rejected_escape_emits_one_warn_event_with_reference_and_directory() {
    let root = tree("event");
    let (result, events) = capture(|| read_resolved(&root, "../secret.txt"));
    assert!(matches!(result, Err(ReadError::Escape(_))));
    let escapes = escape_events(&events);
    assert_eq!(escapes.len(), 1, "one event per rejection: {events:?}");
    let event = escapes[0];
    assert_eq!(event.level, Level::WARN);
    assert_eq!(field(event, "reference"), Some("../secret.txt"));
    let from = field(event, "from").expect("the directory it was resolved from");
    assert!(
        std::path::Path::new(from).ends_with("omsi_escape_event/install"),
        "from = {from}"
    );
    // The file's contents are never logged.
    assert!(events
        .iter()
        .all(|e| e.fields.iter().all(|(_, v)| !v.contains("outside"))));
}

#[test]
fn a_missing_file_is_not_an_escape() {
    let root = tree("missing");
    let (result, events) = capture(|| read_resolved(&root, "Sceneryobjects/Foo/none.sco"));
    assert!(matches!(result, Err(ReadError::NotFound(_))));
    assert!(escape_events(&events).is_empty());
}
