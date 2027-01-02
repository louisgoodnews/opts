---
id: OPTS-134
type: task
title: "Interplay with the ambient occlusion setting"
status: backlog
resolution: null
priority: low
severity: minor
milestone: M-0175
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-24
updated: 2027-01-02
---

# OPTS-134: Interplay with the ambient occlusion setting

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-134 (Epic 3 of [M-0175](../../../src/roadmap/phase-12/M-0175.md)) |
| **Severity** | minor (visual; blocks the AO deliverable of M-0122) |
| **Milestone** | [M-0175](../../../src/roadmap/phase-12/M-0175.md) |
| **Status** | open: proposed 2026-12-03; no interplay test commit found, only a desk note ([note](../../../dev/research/iss134-2026-12-24.md)) |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |

## Goal

The override must not change behaviour when ambient occlusion is off or the anti-aliasing is MSAA.

## Story 3.1: the override is independent of the AO enablement

- [ ] Check that `ao_for` in `crates/opts-ambient-occlusion/src/lib.rs` is unchanged by the glass work. Verified by: its existing tests stay green.
- [ ] Add a test that the override applies with AO off too, so the glass look does not depend on the setting. Verified by: the test.

## Story 3.2: no effect with MSAA

- [ ] Add a test that with `msaa4` nothing about the picture changes. Verified by: the test, plus the byte comparison in OPTS-135.

## Done when

- All stories above are checked, and the gates pass.

## Research (2026-12-24)

[Research note](../../../dev/research/iss134-2026-12-24.md)

`ao_for` is unchanged and has tests; the override is independent of the AO setting by crate layering, but no test asserts it, and the `msaa4` byte-identical claim has no test or step.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence: Research section (read); `crates/opts-ambient-occlusion/src/lib.rs:70` defines `ao_for` (read). `decision-memos-2026-12-27.md` section C: "no decision needed; add two tests" (read).

Open questions: 1.

### Q1. Add the two interplay tests (override with AO off; no change with `msaa4`)?

- **(a) Yes: add both tests.** Benefit: the two claims in the ticket are checked, not assumed. Cost: two tests. Risk: none.
- **(b) Accept the desk note and skip the tests.** Benefit: none. Cost: the "byte-identical with MSAA" claim stays unverified.
- **Recommendation: (a).** The `msaa4` claim is the only one the research says has no test or step. **If deferred:** the claim stays unverified; the visual result is unchanged.
- **Owner needs to provide:** nothing.

### Decision order for this ticket
Q1.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Add both interplay tests; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
