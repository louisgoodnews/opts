---
id: OPTS-167
type: task
title: "N3: compile vehicle scripts to a flat tape per vehicle class (research)"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0194
epic: null
blocked_by: []
relates_to: [OPTS-237, OPTS-236]
commits: []
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-167: N3: compile vehicle scripts to a flat tape per vehicle class (research)

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0194](../../../src/roadmap/phase-20/M-0194.md) (phase 20) |
| **Status** | open: spike answered on desk 2026-12-27: no-go for the tape as specified; measurement in [OPTS-237](OPTS-237-perf-script-vm-dispatch-bench.md), new traffic follow-up [OPTS-236](OPTS-236-perf-ai-traffic-writes-per-frame.md). See "Spike answers, 2026-12-27" in the desk note |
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

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. The spike has been answered; this brief covers the one decision left: whether the tape is reopened.

**Evidence (from the two closed follow-ups; verified by their ticket text).** OPTS-237 (`status: done`, 2026-12-31): a plain op costs about 8.5 to 10 ns; a call adds about 33 ns per unit, and a string pair about 68 ns per unit. It does not show that dispatch dominates a real vehicle script, because the op mix of real scripts was not measured. OPTS-236 (`status: done`, 2026-12-31): the host-side `writes()` scan was O(program size) per name per frame and is now a table read once (`writes` at `crates/opts-sim/src/script/inspect.rs:24`, verified; the call site `crates/opts-world-load/src/traffic/ai_script/frame.rs:67`, verified). On a synthetic program that share fell from 210 % of one `run_frame` to 1.08 %.

The ticket's premise is already wrong: names are resolved at compile time (state note §3.1, second-hand).

### Question 1. Reopen the tape?

- **(A) Keep the no-go (recommended).** Benefit: no new VM; the measured host cost is already fixed. Cost: none now. Risk: a real script could be dominated by dispatch; the evidence does not rule it out.
- **(B) Build the tape now.** Cost: a compiler and a second VM path to keep deterministic; the 3× falsifier has no tape to test. Risk: high effort for a gain nobody measured.
- **(C) Measure real vehicle scripts first**, counting executed ops by kind on the owner's installation. Only this can reopen the tape. Cost: owner machine and game data. Risk: none; the output is counts, not script text (CLAUDE.md §8).

**Recommendation: (A) now; (C) if the owner wants the question answered.** **If the owner defers:** the ticket remains a closed-in-practice no-go.

**Owner provides:** (C) only: the op-kind counts from a game run. Also a decision to close OPTS-167 as no-go. The ticket's own status line says the orchestrator decides.

**Evidence gaps.** Not re-run by me. The 3× falsifier is from the ticket.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Keep the no-go; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
