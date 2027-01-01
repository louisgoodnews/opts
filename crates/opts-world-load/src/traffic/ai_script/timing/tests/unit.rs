//! Unit tests of `opts-world-load/src/traffic/ai_script/timing.rs`.

use super::{Window, WINDOW};

#[test]
fn no_summary_before_the_window_is_full() {
    let mut w = Window::default();
    for _ in 0..WINDOW - 1 {
        assert!(w.push(1.0, 0).is_none());
    }
    assert!(w.push(1.0, 0).is_some());
}

#[test]
fn mean_and_max_over_the_window() {
    let mut w = Window::default();
    let mut last = None;
    for i in 0..WINDOW {
        // Times 0.0, 0.5, 1.0, ... ; counts 0, 1, 2, ... (mod 7).
        last = w.push(f64::from(i) * 0.5, i % 7);
    }
    let s = last.expect("a full window");
    let n = f64::from(WINDOW);
    let ms_mean = 0.5 * (n - 1.0) / 2.0;
    assert_eq!(s.frames, WINDOW);
    assert!((s.ms_mean - ms_mean).abs() < 1e-9);
    assert!((s.ms_max - 0.5 * (n - 1.0)).abs() < 1e-9);
    assert_eq!(s.count_max, 6);
    let count_sum: u32 = (0..WINDOW).map(|i| i % 7).sum();
    assert!((s.count_mean - f64::from(count_sum) / n).abs() < 1e-9);
}

#[test]
fn a_new_window_starts_empty() {
    let mut w = Window::default();
    for _ in 0..WINDOW {
        w.push(10.0, 3);
    }
    // The max of the first window must not carry into the second.
    for _ in 0..WINDOW - 1 {
        w.push(1.0, 0);
    }
    let s = w.push(1.0, 0).expect("second window");
    assert!((s.ms_max - 1.0).abs() < 1e-9);
    assert_eq!(s.count_max, 0);
}
