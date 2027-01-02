---
id: OPTS-191
type: task
title: "Replay format for saved sessions and traffic runs"
status: done
resolution: completed
priority: high
severity: null
milestone: M-0184
epic: null
blocked_by: []
relates_to: []
commits: [63b3a65b, d8827369, 6e4f7dd0, d626f9b7]
labels: []
created: 2026-12-13
updated: 2027-01-02
---

# OPTS-191: Replay format for saved sessions and traffic runs

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0184](../../../src/roadmap/phase-20/M-0184.md) (phase 20) |
| **Status** | done: replay format decided and accepted in [decision 0071](../../../decisions/0071-replay-format.md) (`d8827369`); page §8 points to it (`d626f9b7`). Implementation and its check are separate work under M-0184. |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §8; [determinism-replays.md](../../../src/architecture/determinism-replays.md) §8 |
| **Depends on** | [ADR 0070](../../../decisions/0070-determinism-rules.md) (accepted 2026-12-13, option A) |

## Summary

[determinism-replays.md](../../../src/architecture/determinism-replays.md) §8 says the format is not decided. The rules make a replay possible only if the inputs and the seed are recorded. A format that stores state instead has to be checked against the bit-equality test in §6. Until a format exists, no feature may claim replay support.

## Owner decision (2026-12-13)

Replay format wanted now. It needs its own decision record and a check against §6 before any feature claims replay support (ADR 0070, answer 5). Rule changes that come out of this are signed off by a delegated reviewer agent (ADR 0070, answer 6).

## Questions the research must answer

1. **Input log or state snapshot?** An input log (seed, fixed step count, player and script inputs per step) replays by re-running the step. A state snapshot stores the state and must match the state hash of §6 at each stored step.
2. **What is recorded?** Which inputs cover the traffic step today, and what does the vehicle simulation need before it can be replayed (§9 gaps).
3. **How is the format checked?** Replay the recorded input and compare the state hash per step with the stored hash, on the same machine (§7).
4. **Versioning:** how a format change is handled when the step changes, given that an accepted change to output is recorded in the page and in the change that makes it.
5. **Scope of the first feature:** traffic only, or the whole simulation.

## Acceptance

- [x] (evidence: `63b3a65b`; accepted by decision 0096, `d8827369`) A decision record `docs/decisions/0071-replay-format.md` with options, the recommended format, and the check against §6, marked proposed. The owner or the delegated reviewer accepts it.
- [x] (evidence: `d626f9b7`) The page §8 is updated to point to the decision, and no feature is allowed to claim replay support before the format is accepted and has a passing check.
- [x] (evidence: no replay code in the listed commits) No replay code is written in this issue. Implementation is a separate milestone once the decision is accepted.

## Research (2026-12-24)

Desk research note: [replay format check against ADR 0071 and the code](../../../dev/research/iss191-2026-12-24.md). The traffic step has one random draw, and the vehicle step has no bit-equality test; the decision stays with the owner or reviewer.

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket, ADR 0071 and the desk note. Nothing is accepted yet: ADR 0071 is proposed, and no feature may claim replay support until it is accepted and checked.

**Evidence (verified by me).** The only random draw in the traffic step is `self.rng.below(total)` at `crates/opts-traffic/src/agent/routing.rs:90`, and the generator is seeded at `crates/opts-traffic/src/agent/world.rs:61`. The pinned hash is `GOLDEN` at `crates/opts-traffic/tests/determinism_baseline.rs:21`, checked at `:92`. The vehicle step has no bit-equality test (desk note, §"What the code does today"; `crates/opts-sim/src/vehicle/step.rs:50` exists, verified).

### Question 1. Accept option C (input log with keyframes)?

- **(A) Input log only.** Benefit: small. Cost: a divergence cannot be located; seeking needs a rerun from step 0. Risk: high for debugging.
- **(B) Full state snapshot per step.** Benefit: easy to read. Cost: large (about 2.3 GB for ten minutes at 200 agents, ADR estimate, not measured). Risk: tied to the struct layout.
- **(C) Input log with keyframes** (ADR recommendation). Benefit: localises the first divergent keyframe. Cost: keyframe state must cover more than the six hashed fields. Risk: moderate.

**Recommendation: (C).** **If the owner defers:** no replay feature is possible; nothing else is blocked.

**Owner provides:** acceptance of ADR 0071 by the owner or by a delegated reviewer (ADR 0070, item 6).

### Question 2. Keyframe interval and keyframe content

ADR 0071 proposes K = 64 steps and full-state keyframes. **Recommendation:** K = 64 as a starting point, with full state (not only the hash), so a divergence can be inspected. **Owner provides:** confirmation; the cost can be measured later.

### Question 3. Widen the §6 gate from six fields to the step-relevant state?

The current gate hashes `id`, `lane`, `s`, `speed`, `accel` and `lateral` once at the end of the run. A log that replays to the same six values could still differ elsewhere. **Recommendation: yes, widen it before a replay claim,** which changes ADR 0070 item 5 and so needs the reviewer. **If the owner defers:** the gate stays narrow and replay claims stay forbidden.

### Question 4. Which seed rule is right?

The code draws randomness only for route branches. The doc comment on `TrafficWorld::new` says the seed also fixes lane changes. A text search found no `rng` use in the lane-change code (desk note; the search covered `opts-traffic/src` only). **Recommendation:** correct the doc comment to match the code, unless a lane-change draw is found. **Owner provides:** confirmation.

### Question 5. First scope

Recommended: the traffic step only. The saved-session question (whether a session replay is in scope now) is separate and the owner decides it. **Owner provides:** the scope choice.

**Evidence gaps.** No build, test or replay was run. The lane-graph source path was not traced (desk note).

## Verification note (2027-01-02, branch `agent/verify-wave7`, origin/master `9653ac3b`)

Still in-progress. Checked on master: `docs/decisions/0071-replay-format.md` exists (`63b3a65b`) and its status line reads "proposed (not accepted; the owner or a delegated reviewer decides)". Acceptance item 1 requires acceptance by the owner or the delegated reviewer, which is not on master. Acceptance item 2 (no replay claim before acceptance and a passing check) is not verifiable as met, since no check exists. The desk note `docs/dev/research/iss191-2026-12-24.md` is on master (`25c285f8`, `94ab1305`), but it does not settle the five questions. Open: ADR 0071 acceptance; owner decisions on questions 2 to 5 in the brief.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Accept ADR 0071, option C: input log with keyframes; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: K = 64 with full state, as a starting value; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q3.** Decision 2027-01-02: Widen the section 6 gate before any replay claim. This changes a determinism rule, so the owner applies the text; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q4.** Decision 2027-01-02: Correct the doc comment of `TrafficWorld::new` (`world.rs:54`) after one more search for a draw in the lane-change code; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q5.** Decision 2027-01-02: Traffic step only; saved sessions come later; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).

## Close-out (2027-01-02, swarm b09)

All three acceptance items are met. The seed doc comment of `TrafficWorld::new` now matches the code (Q4, `6e4f7dd0`; a second search found no draw in the lane-change code).

Left for the implementation under M-0184, not part of this ticket: the wider state hash of decision 0096 (Q3) is a change to a determinism rule that the owner applies before any replay claim.
