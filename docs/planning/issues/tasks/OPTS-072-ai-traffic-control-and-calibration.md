---
id: OPTS-072
type: task
title: "AI traffic control methods, splines, legacy AI lists and calibration"
status: blocked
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
updated: 2027-01-02
---

# OPTS-072: AI traffic control methods, splines, legacy AI lists and calibration

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-072 (Phase 4 status audit, 2026-11-26) |
| **Severity** | minor |
| **Milestone** | [M-0049](../../../src/roadmap/phase-4/M-0049.md) AI Road Traffic (depth in [M-0111](../../../src/roadmap/phase-11/M-0111.md)) |
| **Status** | blocked: the `[splinehelper]` arm count needs a scan of an OMSI installation, and the road item has no milestone yet. |

## Problem

AI road traffic runs in the game, and the debug overlay (F10 panel, F11 lanes, Shift+F11 ids) and
scheduled AI are done. Four things in M-0049 stay open:

1. The `traffic.*` control methods: `traffic.scheduled`, `traffic.dump` and `traffic.set_density`
   exist; the others the checklist names are not built.
2. `[splinehelper]` arms of the AI scripts are not handled.
3. Legacy `[ailist]` entries are skipped (depot groups are parsed).
4. Calibration of `trafficdensity` values against OMSI (Q-AI04), and script-driven driving of AI
   vehicles beyond the near-vehicle scripts (see OPTS-078).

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

Full note: [OPTS-072 and OPTS-078 AI traffic research](../../../dev/research/iss072-078-ai-traffic-2026-12-23.md).

- Item 1 (control methods): neither M-0049 nor control-protocol.md names a missing method; only dump and set_density are named, both built. Proposed: one read-only `traffic.density` (note section 2).
- Item 2 (`[splinehelper]`): these are junction arms, spline profiles inside `.sco` objects, not AI scripts. They are parsed but not turned into lanes. No corpus count of arms exists (note section 3).
- Item 3 (legacy `[ailist]`): the parser reads it (`lists.rs:68-71`), so "still skipped" is stale. Proposed: close as read (note section 4).
- Item 4 (Q-AI04): the spawn count is the baseline setting, capped at 25 m per vehicle. The L0 = 80 m formula only feeds a trace line, so L0 calibration does not change counts. Literature check against Wikipedia traffic-flow bands is in section 5.
- Still open for the owner: OMSI measurement (protocol A9), an installation scan for `[ailist]` and `[splinehelper]`, and the hourly-profile check (no source reached).

## Decision brief (2026-12-31)

### Q1. Which `traffic.*` control methods are in scope?

Existing: `traffic.dump`, `traffic.scheduled` and `traffic.set_density` (the ticket, Evidence). The research says neither M-0049 nor `control-protocol.md` names a missing method (`docs/dev/research/iss072-078-ai-traffic-2026-12-23.md`, section 2).

Options:
- (a) Add one read-only `traffic.density`. Benefit: a way to inspect density without changing it. Cost: one method, one test, one docs line. Risk: low.
- (b) Record the checklist as met with the three existing methods. Benefit: no work. Cost: the checklist is not re-read. Risk: a method the owner expected is missing.
- (c) Build the full list the checklist might name. Cost: unknown, since the list is not in the ticket.

Recommendation: (a), with the check that M-0049's checklist (not read here) names no other method.

Owner provides: the choice.

### Q2. `[splinehelper]` arms: an AI-script item or a road item?

The research says these are junction arms and spline profiles inside `.sco` objects, not AI scripts, and they are parsed but not turned into lanes (research section 3). No corpus count exists.

Options:
- (a) Move the item out of the AI-script card into the road or junction work, and record the corpus count as a to-do. Benefit: the card matches what the item is. Cost: a card edit and a new home. Risk: the item may lose its owner.
- (b) Implement the arms now. Benefit: lanes at junctions. Cost: large and unmeasured, with no count. Risk: high.

Recommendation: (a). Owner provides: the new home (a milestone), or a yes to (a) with "home to be decided".

### Q3. Legacy `[ailist]` is read, so the "still skipped" claim is stale.

The parser reads it: `crates/opts-omsi-map/src/formats/map/lists.rs` uses `opts_omsi_ailist::legacy` (line 11, verified), and the research cites lines 68-71 (not opened here). `docs/src/roadmap/phase-4/M-0049.md:42` still says "legacy `[ailist]`" is open (verified).

Options: (a) close as read, and fix the M-0049 line (benefit: matches code; cost: an edit); (b) keep open until a corpus scan. Recommendation: (a). Owner provides: a yes. An installation scan is a separate, optional step.

### Q4. Calibration of `trafficdensity` against OMSI (Q-AI04, `docs/src/roadmap/phase-4/M-0049.md:52`).

The spawn count is the baseline, capped at 25 m per vehicle; the L0 = 80 m formula only feeds a trace line, so calibrating L0 changes no counts (research section 5). What is missing is an OMSI measurement (protocol A9 in the research), which needs a game run.

Options: (a) run the OMSI measurement and record the answer; (b) record Q-AI04 as answered by the code's own baseline, and mark the OMSI calibration as not planned. Recommendation: (b) until a reference run exists.

Owner provides: either an OMSI reference measurement, or the decision for (b).

If the owner defers: the ticket stays in progress, with the four items open.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Add one read-only `traffic.density`; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: `[splinehelper]` arms are a road item; the milestone stays to be assigned; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: Close the `[ailist]` point as read and fix the M-0049 line; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q4.** Decision 2027-01-02: Q-AI04 is answered by the code's baseline; OMSI calibration is not planned; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Close-out (2027-01-02)

2027-01-02 swarm b02: blocked, no OMSI installation here for the `[splinehelper]` count, and the owner assigns the milestone of the road item (decision 0099, Q2). Recorded in M-0049: the legacy `[ailist]` point as read (Q3) and the answer to Q-AI04 (Q4). Still open in code: the read-only method `traffic.density` with its test and docs line (Q1).
