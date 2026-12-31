---
id: ISS-167
type: task
title: "N3: compile vehicle scripts to a flat tape per vehicle class (research)"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0194
epic: null
blocked_by: []
relates_to: [ISS-237, ISS-236]
commits: []
labels: []
created: 2026-12-11
updated: 2026-12-27
---

# ISS-167: N3: compile vehicle scripts to a flat tape per vehicle class (research)

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0194](../../../src/roadmap/phase-20/M-0194.md) (phase 20) |
| **Status** | open: spike answered on desk 2026-12-27: no-go for the tape as specified; measurement in [ISS-237](ISS-237-perf-script-vm-dispatch-bench.md), new traffic follow-up [ISS-236](ISS-236-perf-ai-traffic-writes-per-frame.md). See "Spike answers, 2026-12-27" in the desk note |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §5 N3; §7.2 item 5 |

## Summary

The OMSI script VM (`opts-sim/src/script/`) looks names up at run time. A tape with indices resolved at load time and one specialised step per vehicle class may be faster. The script step is not in the profile today.


## Owner decision (2026-12-11)

N3 decided 2026-12-11: research spike first (the M-0194 bench decides go or no-go).
## Falsification

- Falsified if the tape is not at least 3× faster on the 1,000-vehicle script bench, or outputs differ.
- Behaviour inferred from `.osc` scripts in prose only (CLAUDE.md §8).

## Research (2026-12-23)

Desk research note: [iss162-178-sim-data-structures-2026-12-23](../../../dev/research/iss162-178-sim-data-structures-2026-12-23.md).

- Answered: the VM already looks up no names for variables, constants, curves or system values; names are resolved at compile time into `Vec` slots (section 3.1). Premise of the tape is wrong as stated.
- Still run-time name/hash work: `Call` (`HashMap`), `External`, `Event`, string ops, and the AI traffic host loop with `writes()` O(ops) per name per frame (`frame.rs:66-68`, `inspect.rs:23-32`) (section 3.2, 3.3).
- Proposed no-go for the tape. Measure first on the host write path (its own issue). Bench proposed: `crates/opts-benchmark/benches/script_vm.rs` (section 3.4).
- Open: dispatch share of run time (needs the bench on an idle machine).
