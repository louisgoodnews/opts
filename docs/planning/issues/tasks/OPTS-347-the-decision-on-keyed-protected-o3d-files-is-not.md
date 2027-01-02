---
id: OPTS-347
type: task
title: "The decision on keyed (protected) o3d files is not recorded: question Q-008 says analysis stops, the addenda continue it"
status: backlog
resolution: null
priority: low
severity: null
milestone: null
epic: OPTS-200
blocked_by: []
relates_to: [OPTS-202]
commits: []
labels: [docs, research]
created: 2027-01-01
updated: 2027-01-02
---

# OPTS-347: The decision on keyed (protected) o3d files is not recorded: question Q-008 says analysis stops, the addenda continue it

## Description

Gap G9 of R-202 ([report, section 2](../../../dev/research/blender-toolkit/202-opts-content-formats.md#2-gaps-in-the-docs)), found while researching [OPTS-202](OPTS-202-opts-content-formats-an-agent-must-know.md) for the epic [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md).

`o3d.md` Q-008 says analysis of keyed files "stops until the maintainer decides". Addenda 4 to 16 (`o3d.md:374-591`) record the decoding. The decision is not recorded anywhere in the doc set. Keyed files must not be written or decoded by the SDK (`docs/src/editor/README.md:84`). This is an owner decision.

## Done when

- [ ] The owner's decision on keyed files is recorded in a decision record under `docs/src/adr/` or `docs/dev/decisions/`, with its date.
- [ ] Q-008 in `o3d.md` links to that record and is closed or restated.
- [ ] The SDK policy (no decoder, no writer for keyed meshes) is stated in the same record. Clean-room rules of ADR-0002 still apply.

## Resolution

Open.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Open on 2027-01-02, not decided. Recommendation: Show them read-only as today; never write, export or convert them; no further analysis; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
