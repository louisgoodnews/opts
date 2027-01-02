---
id: OPTS-197
type: task
title: "Mesh fidelity: project-lead sign-off and size-limit regression test (from M-0066)"
status: blocked
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [7aa1d6f8]
labels: []
created: 2026-12-21
updated: 2027-01-02
---

# OPTS-197: Mesh fidelity: project-lead sign-off and size-limit regression test (from M-0066)

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none; moved from [M-0066](../../../src/roadmap/phase-10/M-0066.md), which closed 2026-12-21 by owner request |
| **Status** | blocked: the project lead's sign-off and the audit rerun on installed mesh data (an OMSI installation) cannot be done here. |
| **Area** | `opts-bevy` mesh validation (`crates/opts-bevy/src/model.rs:33`, the `MAX_PLAUSIBLE_EXTENT_M` limit); mesh audit registry |

## Summary

All M-0066 tasks are ticked and merged (`06078494`, `ccc15ae1`). Two items were left open when the milestone closed:

1. **Project-lead sign-off.** The lead accepts the parked-car, BRT Citaro, building and lantern fixes as done. The lead can name any map and position where a defect still shows; the Chicago blocks (`DBC_Map`) still need a distant view (registry MI-0039), which conflicts with M-0066's "from 30 m up" wording.
2. **Size-limit regression test.** The 3000 m plausible-extent limit (`MAX_PLAUSIBLE_EXTENT_M`, `model.rs:33`; validation in `validate.rs:39`) has no test that names it. Add one, or record why none is needed.

Also: no fleet-wide audit rerun after the fixes is cited in the registry. Rerun the offline audit once and record the outlier count.

## Acceptance

- The project lead's sign-off is recorded here, with the date, and any named map and position is either fixed or registered as a content defect with evidence.
- [x] (evidence: `validate_tests.rs`, `7aa1d6f8`; not rerun here) A regression test fails if the extent limit is removed or changed to something implausible, or this file records why none is needed.
- The fleet-wide audit rerun outlier count is recorded in the mesh issue registry.

---

*Source: M-0066 triage, 2026-12-21.*

## Research (2026-12-24)

Desk research note: [extent limit, sign-off and audit rerun](../../../dev/research/iss197-2026-12-24.md). The size-limit regression test already exists in `validate_tests.rs`, so the second item is stale; the lead sign-off and the audit rerun are still open.

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and the desk note. Item 2 is already done in code. Items 1 and 3 need the project lead and a build; the brief gives the options.

**Stale premise (verified).** The ticket says no test names the 3,000 m limit. Three tests exist in `crates/opts-bevy/src/model/o3d_loading/validate_tests.rs`: the constant is pinned to `3000.0` (line 40), a mesh just under passes (line 45), and a mesh just over is rejected (line 55). The check is at `validate.rs:39-40` and the constant at `crates/opts-bevy/src/model.rs:33` (both verified). I did not run the tests.

### Question 1. Close item 2 by documentation?

- **(A) Yes: update the ticket to cite the three tests** (recommended). Benefit: the record matches the code. Cost: none. Risk: the tests were not run by me; the gate must run them.
- **(B) Tighten the test with a reason** (a fixture tied to the largest accepted mesh). Cost: the largest accepted mesh is not recorded. Risk: a test that pins a number nobody can explain.

**Recommendation: (A).** **If the owner defers:** no effect.

**Owner provides:** confirmation of (A).

### Question 2. Project-lead sign-off

The sign-off needs a named project lead and a written line with the date. The ticket names no person. Options: (A) a written line in the ticket naming the map and position checked, or "no defect found"; (B) a play-through recorded with the map and position. **Recommendation: (A), one line, with the map and position.** Any defect found is either fixed or registered as a content defect.

**Owner provides:** the lead's name or role, and the sign-off line.

### Question 3. Chicago blocks (`DBC_Map`) and the distant view

The registry says the blocks "need a view from a distance, not yet taken" (MI-0039, `docs/src/quality/mesh-issue-registry.md:83`, per the note). M-0066 says "from 30 m up". **Options:** (A) accept the 30 m view and record MI-0039 as checked at that distance; (B) take the distant view and register the result. **Recommendation: (B)**, because the registry itself asks for it, and it needs a game run. **Owner provides:** the view and the result.

### Question 4. Hamburg backdrops above the limit

Backdrops up to 3,200 m (MI-0058) are larger than the 3,000 m limit, so they are rejected. The docs describe this as intended. The comment at `model.rs:27-32` says "up to 3,200 m observed". **Options:** (A) keep the rejection as intended and correct the comment (recommended); (B) raise the limit with a reason and a test. **Owner provides:** confirmation that skipping them is intended.

### Question 5. Audit rerun outlier count

The offline audit (`crates/opts-omsi/examples/mesh_audit.rs`, per the note) has not been rerun after the fixes. **Recommendation:** rerun once without decode (fast), record the count, and set no pass threshold yet. **Owner provides:** a build and the owner's mesh data, or the agent can run it with the data present.

**Evidence gaps.** The audit count and the lead sign-off are not in the repository; I did not run the tests.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Cite the three tests in the ticket; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: One dated line with map and position, or "no defect found"; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: Take the distant view and register the result (MI-0039); see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q4.** Decision 2027-01-02: Backdrops above 3,000 m stay rejected; correct the comment in `model.rs`; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q5.** Decision 2027-01-02: Repeat the audit once, without decoding, and record the count; no threshold; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Blocked (2027-01-02)

2027-01-02 swarm b09: blocked, the project lead's sign-off and the audit rerun on installed mesh data (an OMSI installation) cannot be done here.

Item 2 is met: `crates/opts-bevy/src/model/o3d_loading/validate_tests.rs` (`7aa1d6f8`) pins the 3000 m limit and tests both sides of it (decision 0099, Q1). Also open: the distant view of MI-0039 (Q3, a game run) and the `model.rs` comment on backdrops (Q4).
