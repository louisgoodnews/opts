---
id: OPTS-330
type: epic
title: "Epic: count Anima rule steps per tick in the same ledger as the frame budget (P7)"
status: blocked
resolution: null
priority: low
severity: null
milestone: null
epic: null
blocked_by: [OPTS-326, OPTS-331]
relates_to: []
commits: []
labels: [research, anima, performance]
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-330: Epic: count Anima rule steps per tick in the same ledger as the frame budget (P7)
## Description

Anima has no runtime in the repository yet; its time model (no threads, a sequence runs until its next `wait`, fixed order by identity) is in `docs/src/anima/04-time-and-rules.md` §4.1 and §4.2. No per-rule cost is measured. Proposal P7 in [cross-runtime-proposals-2026-12-31.md](../../../dev/research/cross-runtime-proposals-2026-12-31.md): count steps per rule and tick and feed them into the ledger of OPTS-329. Measurement only until the runtime exists.

## Planned child tasks (not yet filed)

- Count VM-equivalent steps per tick on one replay of the dense map (after OPTS-326).
- Decide with the owner whether the count joins the budget (OPTS-331).

## Done when

- [ ] Steps per tick and time per step are measured on one replay.
- [ ] The owner decision on whether to meter Anima is recorded in OPTS-331.
