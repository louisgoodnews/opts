---
id: ISS-237
type: task
title: "script VM dispatch bench for the tape decision"
status: backlog
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [ISS-167]
commits: []
labels: []
created: 2026-12-27
updated: 2026-12-27
---

# ISS-237: script VM dispatch bench for the tape decision

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none (measurement for [ISS-167](ISS-167-perf-n3-script-tape.md), research spike 2026-12-27) |
| **Status** | open: not Ready. Needs an idle machine for the timing run |
| **Area** | performance, script VM benchmarks |

## Summary

The tape decision in ISS-167 depends on one number: the share of run time spent in dispatch, as against `Call`, `External`, `Event` and string operations. The desk note (`docs/dev/research/iss162-178-sim-data-structures-2026-12-23.md`, section 3.4) proposes a synthetic bench `crates/opts-benchmark/benches/script_vm.rs` with variants that remove calls and string ops. No such bench exists yet.

## Acceptance criteria

- Add `crates/opts-benchmark/benches/script_vm.rs` as the desk note section 3.4 defines: a synthetic script written in the bench (no OMSI text), 1,000 forked engines, clones outside the timed region.
- Record time per frame and ns per op, with and without calls, and with and without string ops.
- Decision rule written in the ISS-167 note: the tape is re-opened only if dispatch dominates. The 3× falsifier stays as in ISS-167.

## Clean-room note

The script is synthetic. No OMSI script or asset is read or copied (ADR-0002).
