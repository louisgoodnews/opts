//! The content page fills in as its facts arrive, and the scan chip waits for them.

use super::*;

/// M-0088: whatever the facts cost, the page builds within a frame budget, shows "Calculating..."
/// and fills in when the answer arrives. The provider takes 3 seconds in all.
///
/// Frame cost is measured as CPU time, not wall time (OPTS-030, owner decision on the load-sensitive
/// wall-clock check). Each frame's cost is the CPU time the calling thread (`CLOCK_THREAD_CPUTIME_ID`)
/// spends inside `app.update()`. The median of five idle frames while the facts are still pending is
/// the baseline; the worst frame during fill-in must stay under ten times that baseline.
///
/// What it measures: the work this thread does for the frame. What it does not catch: time the
/// thread spends waiting (I/O, sleeps, preemption by other processes), and work that Bevy's task
/// pool runs on other threads, which this clock does not count. Contention therefore does not
/// inflate the number. The limit has no absolute 33 ms floor: a fixed wall-clock budget was the
/// load-sensitive part. A 1 ms floor only keeps a near-zero baseline from making the limit zero.
/// On non-Unix targets there is no thread CPU clock here, so the frame check is skipped and the
/// logic assertions still run.
#[test]
fn the_content_page_builds_within_a_frame_and_fills_in_when_the_facts_arrive() {
    const FLOOR: Duration = Duration::from_millis(1);
    const BASELINE_FRAMES: usize = 5;
    const FACTOR: u32 = 10;
    let started = std::time::Instant::now();
    let (mut app, _, _) = page_app_with(
        "content-freeze",
        "content",
        Arc::new(SlowFacts(Duration::from_millis(1500))),
    );
    let keys =
        |app: &mut App| -> Vec<(super::super::super::info::ContentLine, &'static str, String)> {
            let mut q = app.world_mut().query::<(
                &super::super::super::info::ContentLine,
                &opts_gui::l10n::L10nKey,
                &opts_gui::l10n::L10nArgs,
            )>();
            q.iter(app.world())
                .map(|(l, k, a)| (*l, k.0, format!("{:?}", a.0)))
                .collect()
        };
    assert!(
        started.elapsed() < Duration::from_millis(1500),
        "building the page waited for the facts"
    );
    let first = keys(&mut app);
    assert_eq!(first.len(), 3, "the three lines exist at once: {first:?}");
    assert!(
        first.iter().all(|(_, k, _)| k.ends_with("-pending")),
        "placeholders first: {first:?}"
    );
    let mut idle: Vec<Duration> = (0..BASELINE_FRAMES)
        .filter_map(|_| frame_cpu_time(&mut app))
        .collect();
    idle.sort();
    let baseline = idle.get(BASELINE_FRAMES / 2).copied();
    let mut worst: Option<Duration> = None;
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(cpu) = frame_cpu_time(&mut app) {
            worst = Some(worst.map_or(cpu, |w| w.max(cpu)));
        }
        let now = keys(&mut app);
        if now.iter().all(|(_, k, _)| !k.ends_with("-pending")) {
            let all: String = now.iter().map(|(_, k, a)| format!("{k} {a}")).collect();
            for n in ["679543", "75313", "947", "20000"] {
                assert!(all.contains(n), "{n} missing in {all}");
            }
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the facts never arrived: {now:?}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    match (baseline, worst) {
        (Some(baseline), Some(worst)) => {
            let limit = (baseline * FACTOR).max(FLOOR);
            assert!(
                worst < limit,
                "a frame used {worst:?} of CPU time while the facts were gathered (limit {limit:?}, idle baseline {baseline:?})"
            );
        }
        _ => eprintln!("no thread CPU clock on this target: frame CPU check skipped"),
    }
}

/// CPU time the calling thread spends in one `app.update()`, or `None` without a thread CPU clock.
fn frame_cpu_time(app: &mut App) -> Option<Duration> {
    let before = thread_cpu_now();
    app.update();
    Some(thread_cpu_now()?.saturating_sub(before?))
}

/// The calling thread's CPU time since its start (`CLOCK_THREAD_CPUTIME_ID`).
#[cfg(unix)]
#[allow(unsafe_code)]
fn thread_cpu_now() -> Option<Duration> {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `clock_gettime` only writes the `timespec` it is given, and `ts` is a valid,
    // exclusively borrowed local for the duration of the call.
    let rc = unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut ts) };
    (rc == 0).then(|| Duration::new(ts.tv_sec as u64, ts.tv_nsec as u32))
}

#[cfg(not(unix))]
fn thread_cpu_now() -> Option<Duration> {
    None
}

/// The scan chip never claims a verdict before the facts are there.
#[test]
fn the_scan_chip_says_it_is_checking_until_the_facts_arrive() {
    let (mut app, _, _) = page_app_with(
        "content-chip",
        "content",
        Arc::new(SlowFacts(Duration::from_millis(600))),
    );
    let label = |app: &mut App| {
        let mut q = app
            .world_mut()
            .query_filtered::<&opts_gui::l10n::L10nKey, With<super::super::super::scan_status::ScanChipLabel>>();
        q.iter(app.world()).next().map(|k| k.0)
    };
    assert_eq!(label(&mut app), Some("scan-chip-pending"));
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while label(&mut app) == Some("scan-chip-pending") {
        assert!(std::time::Instant::now() < deadline, "no verdict");
        app.update();
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(label(&mut app), Some("scan-chip"));
}
