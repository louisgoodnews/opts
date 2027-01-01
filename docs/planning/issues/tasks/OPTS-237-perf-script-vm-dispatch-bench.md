---
id: OPTS-237
type: task
title: "script VM dispatch bench for the tape decision"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0194
epic: null
blocked_by: []
relates_to: [OPTS-167]
commits: [c9b306c0]
labels: []
created: 2026-12-27
updated: 2026-12-31
---

# OPTS-237: script VM dispatch bench for the tape decision

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none (measurement for [OPTS-167](OPTS-167-perf-n3-script-tape.md), research spike 2026-12-27) |
| **Status** | done (2026-12-31, `c9b306c0`): 8.5 to 10 ns per plain op, stable over two runs. The script tape (OPTS-167) stays a no-go: the bench does not show that dispatch dominates; the op mix of real vehicle scripts was not measured. |
| **Area** | performance, script VM benchmarks |

## Summary

The tape decision in OPTS-167 depends on one number: the share of run time spent in dispatch, as against `Call`, `External`, `Event` and string operations. The desk note (`docs/dev/research/iss162-178-sim-data-structures-2026-12-23.md`, section 3.4) proposes a synthetic bench `crates/opts-benchmark/benches/script_vm.rs` with variants that remove calls and string ops. No such bench exists yet.

## Acceptance criteria

- Add `crates/opts-benchmark/benches/script_vm.rs` as the desk note section 3.4 defines: a synthetic script written in the bench (no OMSI text), 1,000 forked engines, clones outside the timed region.
- Record time per frame and ns per op, with and without calls, and with and without string ops.
- Decision rule written in the OPTS-167 note: the tape is re-opened only if dispatch dominates. The 3× falsifier stays as in OPTS-167.

## Clean-room note

The script is synthetic. No OMSI script or asset is read or copied (ADR-0002).

## Measurement (2026-12-31)

Bench: `crates/opts-benchmark/benches/script_vm.rs` (added on this branch for M-0194). Synthetic script, written in the bench: one `{frame}` block of 64 units, plus one macro (`bump`, two ops) that is called only in the call variant. 1,000 engines forked per iteration (outside the timed part); one 1/64 s `run_frame` per engine is timed. Throughput is the executed ops per frame over all engines (`ops_executed`), so ns/op = time / ops.

| Variant (one thing differs from the base) | Ops per frame | Median frame, run 1 | Median frame, run 2 | Run-to-run diff | ns/op (run 1 / run 2) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| `load_store`: `(L.L.a) (S.L.a)`, cheapest pair, no arithmetic | 128,000 | 1.1006 ms | 1.0900 ms | 1.0 % | 8.6 / 8.5 |
| `arithmetic` (base): load, const, `*`, curve, store | 320,000 | 3.1381 ms | 3.1237 ms | 0.5 % | 9.8 / 9.8 |
| `arithmetic_call`: base + one `(M.L.bump)` call | 512,000 | 5.2221 ms | 5.2819 ms | 1.1 % | 10.2 / 10.3 |
| `arithmetic_string`: base + one `(L.$.s) (S.$.t)` pair | 448,000 | 7.5125 ms | 7.6353 ms | 1.6 % | 16.8 / 17.0 |

Derived, run 1 (run 2 agrees within the same spread): the call adds about 33 ns per unit for three ops (call and its two body ops); the string pair adds about 68 ns per unit, about 34 ns per string op.

Stability: all four variants differ by 5 % or less between the two runs, so the result is stable by the rule set before the measurement.

**Machine:** 4 vCPU Intel Xeon 2.60 GHz VM, 15 GB RAM, Linux 6.18, single thread. **Not idle:** `uptime` load average was 3.9 before run 1 and 2.6 before run 2 (other sessions were building and running). The ticket asked for an idle machine; this run did not have one.

**Commands** (`CARGO_TARGET_DIR` shared, all Cargo calls under `flock .git/prflow/build.lock`):
- `cargo bench -p opts-benchmark --no-default-features --features physics --bench script_vm`, run twice, both exit 0.
- `cargo clippy -p opts-benchmark --no-default-features --features physics --all-targets -- -D warnings` exits 101. The errors are in `tests/script_effects/*`, which use `opts_benchmark::scenery` and `logging` and need the `scenery` feature, so they do not compile without it. This change does not touch them. The scoped run `--lib --bin opts-benchmark --bench script_vm -- -D warnings` is the check for the new code.

**Limits:**
- The mix is synthetic: 64 units of one kind per variant. It does not show the op mix of real vehicle scripts, which was not measured.
- The `ops_executed` counts include the macro body. Each variant's ns/op is comparable only because the ops are counted the same way in each.
- The 3× falsifier of OPTS-167 needs a tape. No tape exists, so the bench cannot test it.
- Host work, `External` and `Event` are not in the bench.
- The OPTS-167 note sets no number for "dispatch dominates", so the rule cannot be applied to these figures as a threshold.

**Decision:** the tape is not re-opened. Its no-go stands. The bench shows a plain op costs about 8.5 to 10 ns, and the call and string ops cost more per op (about 11 and 34 ns). It does not show that dispatch dominates a real vehicle script. That needs the op-kind counts of in-game vehicle scripts (`ops_executed` by kind), which were not taken here. Status stays as it is; the orchestrator decides the ticket state.
