//! Verifies that disabled log levels skip argument evaluation and formatting (OPTS-152 story L),
//! and that `context_span` carries `context_id` into nested structured JSON events.

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use tracing::subscriber::DefaultGuard;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use opts_logging::context::with_context_id;

#[derive(Clone)]
struct BufferWriter(Arc<Mutex<Vec<u8>>>);

impl io::Write for BufferWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().expect("lock").extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for BufferWriter {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

fn install_json_subscriber(max_level: LevelFilter, buf: Arc<Mutex<Vec<u8>>>) -> DefaultGuard {
    tracing_subscriber::registry()
        .with(max_level)
        .with(
            tracing_subscriber::fmt::layer()
                .json()
                .with_current_span(true)
                .with_writer(BufferWriter(buf)),
        )
        .set_default()
}

#[test]
fn disabled_trace_event_never_evaluates_its_arguments() {
    let buf = Arc::new(Mutex::new(Vec::new()));
    let _guard = install_json_subscriber(LevelFilter::INFO, buf);
    let evaluated = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&evaluated);

    tracing::trace!(
        detail = %({
            flag.store(true, Ordering::SeqCst);
            String::from("expensive-formatting")
        }),
        "should be skipped"
    );

    assert!(
        !evaluated.load(Ordering::SeqCst),
        "disabled TRACE event must not evaluate or allocate its field expression"
    );
}

#[test]
fn context_id_span_appears_in_nested_json_event() {
    let buf = Arc::new(Mutex::new(Vec::new()));
    let _guard = install_json_subscriber(LevelFilter::INFO, Arc::clone(&buf));
    let marker = format!("ctx-marker-{}", std::process::id());

    let value = with_context_id(&marker, || {
        tracing::info!("inside context span");
        7
    });
    assert_eq!(value, 7);

    let text = String::from_utf8(buf.lock().expect("lock").clone()).expect("utf-8");
    assert!(
        text.contains("inside context span"),
        "missing event in output: {text}"
    );
    assert!(
        text.contains(&marker),
        "missing context_id `{marker}` in output: {text}"
    );
}
