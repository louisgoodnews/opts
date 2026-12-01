//! Tests of the `frames` reader on small in-memory inputs with hand-computed statistics.
//!
//! Percentile rule: sorted index `floor((n-1)*p)`. 1 % low: mean of the slowest `ceil(n/100)`.

use opts_debugger::frames::Frame;

mod readers;
mod report;
mod summary;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// Frames with the given times in ms; index = position, timestamp = running sum.
fn frames_of(times_ms: &[f64]) -> Vec<Frame> {
    let mut at = 0.0;
    times_ms
        .iter()
        .enumerate()
        .map(|(i, &t)| {
            at += t;
            Frame {
                index: i as u64,
                at_ms: at,
                time_ms: t,
            }
        })
        .collect()
}

/// A CSV input with the given frame times in seconds (fields 1 and 2 are the ones read).
fn csv_of(deltas_s: &[f64]) -> String {
    deltas_s
        .iter()
        .map(|d| format!("0.00000,{d:.5},1.0000,2.0000,0.000,0\n"))
        .collect()
}
