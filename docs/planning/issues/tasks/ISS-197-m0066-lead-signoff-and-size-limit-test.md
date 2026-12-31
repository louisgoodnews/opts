---
id: ISS-197
type: task
title: "Mesh fidelity: project-lead sign-off and size-limit regression test (from M-0066)"
status: in-progress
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
updated: 2026-12-25
---

# ISS-197: Mesh fidelity: project-lead sign-off and size-limit regression test (from M-0066)

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none; moved from [M-0066](../../../src/roadmap/phase-10/M-0066.md), which closed 2026-12-21 by owner request |
| **Status** | in progress: the size-limit regression test is on master (`7aa1d6f8`, `validate_tests.rs`); the project lead's sign-off and the audit rerun are open ([research note](../../../dev/research/iss197-2026-12-24.md)). |
| **Area** | `opts-bevy` mesh validation (`crates/opts-bevy/src/model.rs:33`, the `MAX_PLAUSIBLE_EXTENT_M` limit); mesh audit registry |

## Summary

All M-0066 tasks are ticked and merged (`06078494`, `ccc15ae1`). Two items were left open when the milestone closed:

1. **Project-lead sign-off.** The lead accepts the parked-car, BRT Citaro, building and lantern fixes as done. The lead can name any map and position where a defect still shows; the Chicago blocks (`DBC_Map`) still need a distant view (registry MI-0039), which conflicts with M-0066's "from 30 m up" wording.
2. **Size-limit regression test.** The 3000 m plausible-extent limit (`MAX_PLAUSIBLE_EXTENT_M`, `model.rs:33`; validation in `validate.rs:39`) has no test that names it. Add one, or record why none is needed.

Also: no fleet-wide audit rerun after the fixes is cited in the registry. Rerun the offline audit once and record the outlier count.

## Acceptance

- The project lead's sign-off is recorded here, with the date, and any named map and position is either fixed or registered as a content defect with evidence.
- A regression test fails if the extent limit is removed or changed to something implausible, or this file records why none is needed.
- The fleet-wide audit rerun outlier count is recorded in the mesh issue registry.

---

*Source: M-0066 triage, 2026-12-21.*

## Research (2026-12-24)

Desk research note: [extent limit, sign-off and audit rerun](../../../dev/research/iss197-2026-12-24.md). The size-limit regression test already exists in `validate_tests.rs`, so the second item is stale; the lead sign-off and the audit rerun are still open.
