# Performance Measurement Protocol

| Metadata | Value |
| :--- | :--- |
| **Status** | 📝 Proposed 2026-12-11, for owner acceptance (M-0183, OPTS-155). Not yet accepted. |
| **Code** | `scripts/measure_gate.py` (idle gate and report line), `scripts/bench_compare.py` (comparison rule) |
| **Source** | [performance paradigm audit](../../dev/audits/perf-paradigms-2026-12-11.md) §2.2, §7.3, §7.4 |

This page is the protocol every performance claim in Phase 20 must follow. A number that was not taken
under this protocol is not evidence for or against a change.

## 1. Idle-machine rule

* Before each run the 1-minute load average must be **below 2** on the 16 threads of the workstation.
  The 60 seconds before a run count: the load must stay below 2 for 60 s, otherwise the run is aborted.
* A run that starts with a 1-minute load average of **2 or higher is invalid**. It is
  recorded as invalid, with its numbers, and is not used as evidence (CLAUDE.md §5). The board records
  that frame times taken on a loaded machine could not separate the settings (`docs/planning/BOARD.md:117`,
  `:166`).
* The load is measured **only before** a run. The game's own load during a run is expected and does
  not invalidate it. A reading taken after the run may be recorded for information, but it does not
  decide validity (owner decision of 2026-12-11).
* Run `python3 scripts/measure_gate.py` immediately before the run. It exits with code 3 and a message
  when the 1-minute load is 2 or higher, and otherwise prints one JSON line.

## 2. What every report contains

Each report pastes, unedited:

1. the JSON line of `scripts/measure_gate.py`: timestamp, `uptime` (load averages at the start), load
   averages for 1, 5 and 15 minutes, thread count, and the state of `game.lock` and `heavy.lock`
   (`absent`, `present` with size and mtime, or `unknown` when the folder named by the environment
   variable was not found);
2. the build (commit hash), the quality settings and the route or case name;
3. the five repetitions, the statistics of section 3 and the spread (lowest to highest repetition).

A lock that is `present` means another session may be building or running a game. The run is then
recorded with that state; it is not dropped silently, and it is not used for comparisons.

The lock files are only read. The gate never takes or holds `game.lock` or `heavy.lock`. Builds and game
runs follow the shared-machine rules of CLAUDE.md §4 and the other session's locks.

## 3. Repetitions and statistics

* **Five repetitions** of each run, the same build, quality and route.
* Report the **average**, the **median**, the **p99** (99th percentile of the frame time) and the
  **1 % low** (the frame rate of the slowest 1 % of frames) for each run. The frame figures come from
  `render.stats`.
* The **run-to-run spread** is the lowest to the highest of the five repetitions. A change counts only
  when its result lies outside that spread. A difference inside the spread is reported as "same".
  This is the rule the M-0122 run used (`docs/planning/BOARD.md:117`).

## 4. Benches and the 5 % rule

* Criterion benches in `opts-benchmark` are compared with `scripts/bench_compare.py`: a case is a
  **regression** when it is slower than the base by **more than 5 %** and the two 95 % confidence
  intervals **do not overlap**. Both runs are taken on a quiet machine under section 1.
* The comparison is not a CI gate. Shared runners vary by far more than the threshold; the audit's
  measurement of 2026-11-05 saw up to 53 % swing for identical code under another program's load.
* The traffic, compose and coordinator benches report their parameters (agent count, tile count,
  pixel size) in the output. The spawn and script benches come with M-0186 and M-0194.

## 5. Profiling limit

* `perf` and `gdb -p` are not available: `ptrace` is blocked in the sandbox
  (`performance-profiling.md:24`). Do not cite a result from either tool, and do not plan a step that
  needs them.
* Use the `profile` layer (the 15-second system summary, `OPTS_SYSTEM_TIMING`) and Bevy `trace` spans
  ([performance profiling](performance-profiling.md)). Those are the sources a report may cite.

## 6. Frame targets (owner decision, OPTS-185)

The owner decided on 2026-12-11:

* **60 fps on high settings**;
* **30 fps on low settings**.

These are the targets. **No frame target is a pass or fail rule until this page is accepted.** Until
then a run reports its numbers against the target as information only.

## 7. Estimates from the audit

The audit (§7.4) lists candidate targets. They are **estimates** and are not measured baselines. They
become targets only when the owner confirms each one:

| Subsystem | Candidate (estimate) | Basis |
| :--- | :--- | :--- |
| Frame | p99 below 25 ms and average below 16.7 ms at 60 fps in a drive | M-0122 criterion (`BOARD.md:117`) |
| Tile spawn | no frame above 25 ms from spawn | N1 target, estimate from the 40 to 80 ms record |
| Simulation step | each 64 Hz step below 15.6 ms | the fixed step (`app.rs:88`) |
| Traffic | 10k agents at 64 Hz on 8 workers, bit-identical to 1 worker | N2, estimate |
| Load, cold | Köln cold below 4 s; the other two maps to be measured | `BOARD.md:320` |
| Load, warm | Köln warm below 0.2 s | `BOARD.md:135` |
| Mirror cost | two mirrors below 5 ms of frame CPU on Spandau | estimate; the current figure is 9 ms (`lod-culling.md:122-124`) |

The hardware figures in the audit (cache sizes, memory bandwidth, GPU identity, frequency under AVX-512)
are assumptions or estimates, not readings (audit §2.2, §2.3).

## 8. Fixed inputs

* **Quality:** fixed, not the automatic setting (`graphics.light_quality_mode = custom` with fixed counts,
  as in the LOD notes, `lod-culling.md`).
* **Routes:** a fixed route on Spandau and on Bad Hügelsdorf, the same for every repetition.
* **Load time:** cold means the derived-data cache and the OS page cache are cleared; the cache clear
  (`drop_caches`) needs root. Where it is not available, the report says so. Warm is the second run.
  Three reference maps.

## 9. Not yet decided

* Whether the five frame runs (Spandau and Bad Hügelsdorf) are run by an agent or by the owner. They need
  the game and an idle machine; they are not done by this page.
* Acceptance of this page by the owner. Until then sections 6 and 7 are not pass or fail rules.
