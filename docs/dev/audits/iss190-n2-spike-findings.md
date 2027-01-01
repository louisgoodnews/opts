# OPTS-190 findings: N2 snapshot-then-commit, steady-state breakdown and speed-up bound

- **Date:** 2026-12-13
- **Issue:** [OPTS-190](../../planning/issues/tasks/OPTS-190-perf-n2-snapshot-commit-spike.md) (supersedes [OPTS-166](../../planning/issues/tasks/OPTS-166-perf-n2-snapshot-commit-traffic.md))
- **Recommendation:** no-go for N2 as specified. **Proposed, not decided:** the owner decides.
- **Base:** `8bfa439c` (master changed only docs after it). No code changed; the instrumentation used for the breakdown was reverted before this note was written.

## 1. Result in one paragraph

Even if every phase except the phantom scan ran perfectly in parallel on 8 workers, the speed-up would be about 1.65 to 1.98 times, depending on the agent count. OPTS-190 falsifies N2 when the speed-up at 8 workers is below 2 times. The measured bound is below 2 times at every size, so the speed-up criterion is met for falsification. The hash criterion (identical state for 1, 2, 4 and 8 workers) needs N2 code and is **not tested** here.

## 2. Corrections to earlier notes

- The steady-state breakdown recorded before the phantom-scan block skip (`5cddc00a`) put about 95 % in `add_phantoms` and about 2 % in accel. Both figures are **superseded**. The breakdown below, after that change, shows phantoms at 43 to 55 % and IDM accel at 19 to 23 %. The OPTS-190 and M-0185 notes that said "about 2 % accel" are corrected by this note.

## 3. Method

- Benchmark: `crates/opts-benchmark/benches/traffic_step.rs` (criterion, steady state: one untimed step before timing), 50 obstacles, 1k, 5k and 10k agents.
- Timed runs: five repetitions per size, the unmodified bench. Before each run the 1-minute load was checked (must be below 2, per [the measurement protocol](../../src/architecture/performance-measurement-protocol.md)).
- Breakdown: temporary timing instrumentation in `crates/opts-traffic/src/agent/step.rs`, one run per size, reverted afterwards. Only steps with time above zero were counted; the untimed setup step was excluded (an earlier run that counted it gave unusable shares).
- Raw output: `/home/louisgoodnews/nvme2n1/Dokumente/opts-scratch/work/iss190/timed/` and `.../breakdown/`.

**Machine caveat:** a lock file `game.lock` is present in the scratch folder (0 bytes, dated 2026-12-11, no matching process). The measurement protocol does not use runs with that lock for comparisons. The pre-run load gate was valid for every run. Treat the numbers as indicative, not as a comparison baseline.

## 4. Timed totals (unmodified bench, criterion middle estimate)

| Agents | Five repetitions | Range |
| :--- | :--- | :--- |
| 1k | 384.28, 379.78, 381.61, 385.73, 382.16 µs | 379.8 to 385.7 µs |
| 5k | 1.8501, 1.8143, 1.8387, 1.8392, 1.7975 ms | 1.798 to 1.850 ms |
| 10k | 3.8844, 3.9664, 3.8950, 3.9338, 4.4599 ms | 3.884 to 4.460 ms |

The 10k fifth repetition has a post-run load of 4.54. Its pre-run gate was valid, so it is kept, but it is the outlier of its set.

## 5. Breakdown (final instrumented block of each run; share of the step)

| Phase | 1k | 5k | 10k |
| :--- | :--- | :--- | :--- |
| `phantoms` (add_phantoms) | 54.9 % | 42.8 % | 46.3 % |
| `idm_accel` | 18.8 % | 23.1 % | 21.7 % |
| `lookahead_signal` | 3.6 % | 4.0 % | 3.7 % |
| `refill` | 3.9 % | 3.7 % | 3.7 % |
| `lane_changes` | 1.0 % | 1.7 % | 1.7 % |
| `remove_phantoms` | 0.2 % | 0.5 % | 0.5 % |
| Instrumented total (µs per step) | 367.5 | 1 751.0 | 3 893.2 |

The instrumented totals agree with the unmodified bench within about 4 % at 1k and 5k, and at 10k they match the 3.9 ms timed mean.

## 6. Speed-up bound at 8 workers

Amdahl's law with the shares above, assuming N2 can parallelise the listed phases and nothing else:

- **Accel only** (the phase N2 changes most directly): about 1.2 to 1.25 times across the three sizes.
- **Best case**, everything except the phantom scan and its removal parallel: 1k 1.65, 5k 1.98, 10k 1.87 times.

Both bounds are below 2 times. The 5k best case is close to the line, so a small overhead (worker handoff, memory bandwidth, the merge in fixed order) would only lower it further. The bound ignores those costs, so it is an upper bound.

If the phantom scan were parallelised as a separate change, the bound would rise. That is a different change from N2 and needs its own issue; it is the largest remaining phase.

## 7. Falsification status

| Criterion (from OPTS-190) | Result |
| :--- | :--- |
| Speed-up at 8 workers below 2 times falsifies N2 | Met by both bounds (section 6) |
| Final-state hash identical for 1, 2, 4 and 8 workers | **Not tested**: needs N2 code |

## 8. Recommendation (proposed)

- **No-go for N2 as specified.** The part N2 would parallelise is about a fifth of the step, and parallelising all of it still leaves a speed-up under 2 times at 8 workers.
- Open a separate issue for the phantom scan, which is the largest phase at 43 to 55 %. It is not part of N2.
- Keep the golden hash test as the gate for any future traffic change (ADR 0070 (`docs/decisions/0070-determinism-rules.md`)).

## 9. What was not verified

- The hash criterion (section 7).
- Behaviour with the `game.lock` condition resolved: the timed runs were made while the lock file was present.
- Worker overhead and memory effects: not modelled.
- Build and gate for this note: the documentation commit goes through the pre-commit hook; no code changed.
