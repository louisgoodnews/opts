---
id: OPTS-351
type: task
title: "There is no interior page: interior facts are spread over model_cfg and passengercabin_cfg with open scope questions"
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
updated: 2027-01-01
---

# OPTS-351: There is no interior page: interior facts are spread over model_cfg and passengercabin_cfg with open scope questions

## Description

Gap G13 of R-202 ([report, section 2](../../../dev/research/blender-toolkit/202-opts-content-formats.md#2-gaps-in-the-docs)), found while researching [OPTS-202](OPTS-202-opts-content-formats-an-agent-must-know.md) for the epic [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md).

Interior facts are spread across `model_cfg.md` and `passengercabin_cfg.md`. Q-001 (scope) is unresolved, and Q-007 says both "segment-local" and "vehicle origin" for seat positions (`passengercabin_cfg.md:426`). The report lists interiors as one of five content kinds (R-202 section 1.3).

## Done when

- [ ] A single interior page exists under `docs/src/formats/text/vehicles/`, linked from the vehicle index.
- [ ] Q-001 and Q-007 are resolved, or stated as open with the test that settles them.
- [ ] Seat position units and origin are stated once, and `passengercabin_cfg.md` links to that statement.

## Resolution

Open.
