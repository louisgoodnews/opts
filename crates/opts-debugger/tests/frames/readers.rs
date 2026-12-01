//! The CSV, JSONL and reflect readers: what they read, and how malformed input is named.

use opts_debugger::frames::{frames_report, parse_csv, parse_jsonl, parse_reflect, Format};
use opts_debugger::DebuggerError;

use super::*;

#[test]
fn csv_reads_delta_seconds_as_frame_time() {
    let frames = parse_csv(&csv_of(&[0.010, 0.020, 0.030])).expect("csv");
    let times: Vec<f64> = frames.iter().map(|f| f.time_ms).collect();
    let indices: Vec<u64> = frames.iter().map(|f| f.index).collect();
    assert!(times
        .iter()
        .zip([10.0, 20.0, 30.0])
        .all(|(a, b)| close(*a, b)));
    assert_eq!(indices, vec![0, 1, 2]);
}

#[test]
fn jsonl_reads_dt_and_accumulates_time() {
    let text = concat!(
        "{\"f\":0,\"dt\":0.000,\"s\":{}}\n",
        "{\"f\":1,\"dt\":16.500,\"s\":{\"tile.parse\":[2,3.000,2.000]}}\n",
        "{\"f\":2,\"dt\":33.000,\"s\":{}}\n",
    );
    let frames = parse_jsonl(text).expect("jsonl");
    assert_eq!(
        frames.iter().map(|f| f.index).collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
    assert!(close(frames[1].time_ms, 16.5));
    assert!(close(frames[2].time_ms, 33.0));
    assert!(close(frames[2].at_ms, 49.5));
}

#[test]
fn reflect_summary_is_read_as_written() {
    let text = "frames=600 mean_ms=16.667 p50_ms=16.000 p95_ms=20.000 p99_ms=25.500 fps=60.0 rss_mib=812\ndiag render/x avg=1.0\n";
    let r = parse_reflect(text).expect("reflect");
    assert_eq!(r.frames, 600);
    assert!(close(r.mean_ms, 16.667));
    assert!(close(r.p50_ms, 16.0));
    assert!(close(r.p95_ms, 20.0));
    assert!(close(r.p99_ms, 25.5));
    assert!(close(r.fps, 60.0));
}

#[test]
fn malformed_lines_name_their_line_number() {
    let csv = parse_csv("0.01000,0.01000,1,2,0,0\n0.02000,abc,1,2,0,0\n");
    assert!(matches!(
        csv,
        Err(DebuggerError::Parse {
            format: "csv",
            line: 2,
            ..
        })
    ));
    let jsonl = parse_jsonl("not json\n");
    assert!(matches!(
        jsonl,
        Err(DebuggerError::Parse {
            format: "jsonl",
            line: 1,
            ..
        })
    ));
    let reflect = parse_reflect("mean_ms=1.0\n");
    assert!(matches!(
        reflect,
        Err(DebuggerError::Parse {
            format: "reflect",
            ..
        })
    ));
}

#[test]
fn empty_input_has_no_frames() {
    let report = frames_report("", Format::Csv, 10, 600);
    assert!(matches!(report, Err(DebuggerError::NoFrames)));
}
