//! Unit tests of `opts-debounce/src/lib.rs`.

use super::*;

fn ms(t0: Instant, n: u64) -> Instant {
    t0 + Duration::from_millis(n)
}

#[test]
fn bursts_collapse_into_one_release() {
    let t0 = Instant::now();
    let mut d = Debouncer::new(Duration::from_millis(250));
    for i in 0..5 {
        d.push(PathBuf::from("a.sco"), ms(t0, i * 50));
    }
    assert!(
        d.drain_ready(ms(t0, 300)).is_empty(),
        "still within the window of the last event"
    );
    assert_eq!(d.drain_ready(ms(t0, 460)), vec![PathBuf::from("a.sco")]);
    assert!(d.is_idle());
}

#[test]
fn paths_are_independent() {
    let t0 = Instant::now();
    let mut d = Debouncer::new(Duration::from_millis(100));
    d.push(PathBuf::from("a"), t0);
    d.push(PathBuf::from("b"), ms(t0, 90));
    assert_eq!(d.drain_ready(ms(t0, 120)), vec![PathBuf::from("a")]);
    assert_eq!(d.drain_ready(ms(t0, 200)), vec![PathBuf::from("b")]);
}

#[test]
fn a_never_quiet_file_is_released_at_the_cap() {
    let t0 = Instant::now();
    let mut d = Debouncer::new(Duration::from_millis(250));
    for i in 0..30 {
        d.push(PathBuf::from("log.cfg"), ms(t0, i * 100));
    }
    assert_eq!(d.drain_ready(ms(t0, 2100)), vec![PathBuf::from("log.cfg")]);
}
