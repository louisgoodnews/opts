---
id: OPTS-076
type: task
title: "Pedestrians: crossings and signals, holidays, separation and LOD"
status: blocked
resolution: null
priority: low
severity: minor
milestone: M-0050
epic: null
blocked_by: []
relates_to: []
commits: [f3ef8075, 12f24830, c2e49332]
labels: []
created: 2026-11-26
updated: 2027-01-02
---

# OPTS-076: Pedestrians: crossings and signals, holidays, separation and LOD

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-076 (Phase 4 status audit, 2026-11-26) |
| **Severity** | minor |
| **Milestone** | [M-0050](../../../src/roadmap/phase-4/M-0050.md) Pedestrians |
| **Status** | blocked: the walker waiting at a signal-controlled crossing needs a recorded game run |

## Problem

Walking pedestrians on footpath lanes with gait animation run, and the density curve scales them by
the hour. Open per M-0050 and the checklist: crossings and signals (AI traffic yields on crossings),
holidays, a reaction between walkers, separation, and LOD.

## Evidence

- `docs/src/roadmap/phase-4/M-0050.md:7`: "crossings/signals, holidays, separation and LOD open
  (status sync 2026-10-25)".
- `docs/src/simulation/pedestrians.md` (design page).
- `crates/opts-sim-pedestrian/src/pedestrian/mod.rs` exists; the card above lists crossings and
  holidays as open, and no milestone records them as done.

## Next

1. Specify crossings and signals against the traffic signal programs in M-0049.
2. Add holidays from the settings the card names, then the walker reaction and separation.
3. Measure LOD cost on a dense tile before choosing a model.

## Done when

- Walkers wait at a signal-controlled crossing in a recorded game run.
- Holidays and LOD are either built with a test or recorded as decided.

## Research (2026-12-23)

Full note: [OPTS-076 pedestrians research](../../../dev/research/iss076-pedestrians-2026-12-23.md).

- Built since 2026-11-27 (§2): crossing registration and holds, separation as a same-lane speed-follow rule, frozen walkers beyond 60 m, holiday calendar read. The issue's "Next" 1 is done in code. Still missing: a game-run check, yielding of AI traffic to walkers, and crossings on splines (no light program).
- Signal link (§3): footpath `[path]` with `[use_traffic_light]` shares the light key with road lanes. A walker rule is proposed (§3.4): hold on red and yellow before entry; the stop-line end is open until OMSI's path direction is read.
- Literature (§4): RiLSA 1.2 m/s and MUTCD 3.5 ft/s are confirmed only from secondary snippets; OPTS adult walkers average about 1.4 m/s. StVO §26 from snippets. No pedestrian critical gap found.
- Holidays (§6): decision 0015 covers the timetable, not walkers. Walkers read the holiday kind, but the map's passenger curve has no day field, so holidays change nothing.
- LOD (§7): frozen pose skips only the gait; no measurement exists. Procedure proposed; the owner runs it.
- Open for the owner: a game run that shows a walker holding at red, and the LOD measurement.

## Decision brief (2026-12-31)

### Q1. What does a walker do at a signal-controlled crossing?

The research says the crossing registration and holds are built, and proposes a walker rule: hold on red and yellow before entry. The stop-line end is open until OMSI's path direction is read (`docs/dev/research/iss076-pedestrians-2026-12-23.md`, section 3.4). Links to the crate: `crates/opts-sim-pedestrian/src/pedestrian/mod.rs` exists (verified).

Options:
- (a) Hold on red and yellow before the crossing (the research's rule). Benefit: matches the Done-when line ("walkers wait at a signal-controlled crossing"). Cost: the stop-line end needs the path direction from OMSI (prose reading only). Risk: a wrong stop line in some maps.
- (b) Walkers ignore the signal and cross freely. Benefit: simplest. Cost: fails the Done-when. Risk: looks wrong in a game run.
- (c) Walkers yield to traffic only. Benefit: no signal logic. Cost: same as (b) for the walker side. Risk: low.

Recommendation: (a). Owner provides: the choice, and the game run that shows a walker holding at red (Q4).

### Q2. Holidays: change nothing, or add a holiday curve?

Decision 0015 covers the timetable, not walkers (`docs/decisions/0015-holidays-deferred-in-day-rule.md`, verified exists). Walkers read the holiday kind, but the map's passenger curve has no day field, so holidays change nothing (research §6).

Options:
- (a) Record holidays as a no-op for walkers and close the holiday item. Benefit: honest and cheap. Cost: no holiday behaviour. Risk: low.
- (b) Add a holiday curve key. Benefit: a real effect. Cost: a format question (the map has no day field), and the format is not in the repository. Risk: a guess at the format.

Recommendation: (a). Owner provides: the choice.

### Q3. LOD model.

Frozen pose beyond 60 m skips only the gait (research §7). No measurement exists. Options: (a) accept the frozen-beyond-60 m rule until measured (benefit: it exists; cost: untested cost); (b) measure on a dense tile first, then choose. Recommendation: (a) now, and (b) when the owner runs the dense tile.

Owner provides: a LOD measurement on a dense tile, if (b).

### Q4. Should AI traffic yield to walkers?

Not built (research §2). Owner decides if yielding is in M-0050 or out. Recommendation: out for now, with a note, since the Done-when does not name it.

If the owner defers: walkers hold at red (if Q1 is (a)), and traffic does not yield to them.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Walkers hold on red and yellow before the crossing; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Holidays change nothing for walkers; close the item; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: Keep the pose frozen beyond 60 m until a dense tile is measured; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q4.** Decision 2027-01-02: AI traffic yielding to walkers is out of M-0050, with a note; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Swarm b03 (2027-01-02)

2027-01-02 swarm b03: blocked, the walker waiting at a signal-controlled crossing needs a recorded game run. Done-when 2 (holidays and LOD) is recorded as decided: decision 0099 Q2 (holidays change nothing for walkers) and Q3 (pose frozen beyond 60 m until a dense tile is measured); AI traffic yielding is out of M-0050 (Q4). Done-when 1 remains: it needs the installation and a game run.
