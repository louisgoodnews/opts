---
id: ISS-072
type: task
title: "AI traffic control methods, splines, legacy AI lists and calibration"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: M-0049
epic: null
blocked_by: []
relates_to: []
commits: [be8ece11]
labels: []
created: 2026-11-26
updated: 2026-12-25
---

# ISS-072: AI traffic control methods, splines, legacy AI lists and calibration

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-072 (Phase 4 status audit, 2026-11-26) |
| **Severity** | minor |
| **Milestone** | [M-0049](../../../src/roadmap/phase-4/M-0049.md) AI Road Traffic (depth in [M-0111](../../../src/roadmap/phase-11/M-0111.md)) |
| **Status** | in progress: legacy AI list reader in `be8ece11`; control methods, `[splinehelper]` arms and calibration are open; desk research 2026-12-23, see Research below. |

## Problem

AI road traffic runs in the game, and the debug overlay (F10 panel, F11 lanes, Shift+F11 ids) and
scheduled AI are done. Four things in M-0049 stay open:

1. The `traffic.*` control methods: `traffic.scheduled`, `traffic.dump` and `traffic.set_density`
   exist; the others the checklist names are not built.
2. `[splinehelper]` arms of the AI scripts are not handled.
3. Legacy `[ailist]` entries are skipped (depot groups are parsed).
4. Calibration of `trafficdensity` values against OMSI (Q-AI04), and script-driven driving of AI
   vehicles beyond the near-vehicle scripts (see ISS-078).

## Evidence

- Control table: `"traffic.dump"`, `"traffic.scheduled"`, `"traffic.set_density"` (grep under
  `crates/`).
- `docs/src/roadmap/phase-4/M-0049.md:42`: legacy `[ailist]` "still skipped"; line 52: Q-AI04 open.
- `docs/planning/BOARD.md`, M-0049 block: debug overlay done; "`traffic.*` control methods" open.

## Next

1. List the `traffic.*` methods the checklist needs and decide which are in scope.
2. Implement `[splinehelper]` arms that the corpus uses, with a corpus count.
3. Parse legacy `[ailist]` or record that the corpus does not need it.
4. Calibrate `trafficdensity` against a recorded OMSI reference, or record the decision.

## Done when

- Each listed method has a test in the control table and a line in the docs.
- The corpus count of `[splinehelper]` arms handled is in M-0049.
- Q-AI04 has a recorded answer.

## Research (2026-12-23)

Full note: [ISS-072 and ISS-078 AI traffic research](../../../dev/research/iss072-078-ai-traffic-2026-12-23.md).

- Item 1 (control methods): neither M-0049 nor control-protocol.md names a missing method; only dump and set_density are named, both built. Proposed: one read-only `traffic.density` (note section 2).
- Item 2 (`[splinehelper]`): these are junction arms, spline profiles inside `.sco` objects, not AI scripts. They are parsed but not turned into lanes. No corpus count of arms exists (note section 3).
- Item 3 (legacy `[ailist]`): the parser reads it (`lists.rs:68-71`), so "still skipped" is stale. Proposed: close as read (note section 4).
- Item 4 (Q-AI04): the spawn count is the baseline setting, capped at 25 m per vehicle. The L0 = 80 m formula only feeds a trace line, so L0 calibration does not change counts. Literature check against Wikipedia traffic-flow bands is in section 5.
- Still open for the owner: OMSI measurement (protocol A9), an installation scan for `[ailist]` and `[splinehelper]`, and the hourly-profile check (no source reached).
