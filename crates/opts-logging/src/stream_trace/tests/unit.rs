//! Unit tests of `opts-logging/src/stream_trace.rs`.

use super::*;

#[test]
fn frame_line_is_valid_shape() {
    let st = Stat {
        count: 2,
        total_ns: 3_000_000,
        max_ns: 2_000_000,
    };
    assert_eq!(
        frame_line(7, 16.5, &[("tile.parse", st)]),
        r#"{"f":7,"dt":16.500,"s":{"tile.parse":[2,3.000,2.000]}}"#
    );
}

#[test]
fn spans_record_only_when_enabled() {
    let _ = drain();
    {
        let _t = span("unit.test");
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let got: Vec<_> = drain()
        .into_iter()
        .filter(|(n, _)| *n == "unit.test")
        .collect();
    if ENABLED {
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].1.count, 1);
        assert!(got[0].1.total_ns >= 1_000_000);
    } else {
        assert!(got.is_empty());
        assert_eq!(std::mem::size_of::<Span>(), 0);
    }
}
