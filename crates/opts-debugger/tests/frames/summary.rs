//! The summary, the one-percent low, the windows and the worst frames, by hand.

use opts_debugger::frames::{summarize, windows, worst};

use super::*;

#[test]
fn summary_of_five_frames_is_hand_computed() {
    // Sorted: 10, 20, 30, 40, 1000. Mean 220. Rank floor(4*p): p50 -> 2, p95 -> 3, p99 -> 3.
    let s = summarize(&frames_of(&[10.0, 20.0, 30.0, 40.0, 1000.0])).expect("frames");
    assert_eq!(s.frames, 5);
    assert!(close(s.mean_ms, 220.0));
    assert!(close(s.median_ms, 30.0));
    assert!(close(s.p95_ms, 40.0));
    assert!(close(s.p99_ms, 40.0));
    // ceil(5/100) = 1 frame: the slowest one.
    assert_eq!(s.low_1_percent_frames, 1);
    assert!(close(s.low_1_percent_ms, 1000.0));
    assert!(close(s.worst_ms, 1000.0));
    assert_eq!((s.over_45_ms, s.over_100_ms), (1, 1));
}

#[test]
fn one_percent_low_averages_two_frames_of_two_hundred() {
    // 198 frames of 10 ms, then 50 and 70 ms. Mean 10.5. Rank floor(199*p): p50 -> 99,
    // p95 -> 189, p99 -> 197: all 10 ms. ceil(200/100) = 2 slowest: (50 + 70) / 2 = 60.
    let mut times = vec![10.0; 198];
    times.extend([50.0, 70.0]);
    let s = summarize(&frames_of(&times)).expect("frames");
    assert_eq!(s.frames, 200);
    assert!(close(s.mean_ms, 10.5));
    assert!(close(s.median_ms, 10.0));
    assert!(close(s.p95_ms, 10.0));
    assert!(close(s.p99_ms, 10.0));
    assert_eq!(s.low_1_percent_frames, 2);
    assert!(close(s.low_1_percent_ms, 60.0));
    assert_eq!((s.over_45_ms, s.over_100_ms), (2, 0));
}

#[test]
fn windows_of_two_frames_over_five() {
    // [10, 20] [30, 40] [1000]: window means 15, 35, 1000; medians 10, 30, 1000 (rank 0 of 2).
    let rows = windows(&frames_of(&[10.0, 20.0, 30.0, 40.0, 1000.0]), 2);
    let firsts: Vec<u64> = rows.iter().map(|w| w.first_index).collect();
    let counts: Vec<usize> = rows.iter().map(|w| w.summary.frames).collect();
    assert_eq!(firsts, vec![0, 2, 4]);
    assert_eq!(counts, vec![2, 2, 1]);
    assert!(close(rows[0].summary.mean_ms, 15.0));
    assert!(close(rows[0].summary.median_ms, 10.0));
    assert!(close(rows[0].summary.worst_ms, 20.0));
    assert!(close(rows[1].summary.mean_ms, 35.0));
    assert!(close(rows[1].summary.median_ms, 30.0));
    assert!(close(rows[2].summary.worst_ms, 1000.0));
}

#[test]
fn worst_is_slowest_first_and_ties_keep_file_order() {
    let frames = frames_of(&[10.0, 20.0, 30.0, 40.0, 1000.0]);
    let top: Vec<u64> = worst(&frames, 2).iter().map(|f| f.index).collect();
    assert_eq!(top, vec![4, 3]);
    let tie = frames_of(&[5.0, 5.0]);
    assert_eq!(worst(&tie, 1)[0].index, 0);
    assert!(worst(&frames, 0).is_empty());
}
