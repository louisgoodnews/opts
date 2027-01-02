---
id: OPTS-105
type: task
title: "Re-count the map tiles that exist and fix the spec figure"
status: blocked
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [bf4383b3]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-105: Re-count the map tiles that exist and fix the spec figure

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-105 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (one figure in a draft spec; affects every map-level claim that cites it) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: the second run of `scripts/install_counts.py` (decision 0095, OPTS-105 Q2) needs the OMSI install, which is not on this machine |

## Problem

Two figures for the same thing disagree.

- Spec: `docs/src/formats/map/global-cfg.md` line 202, Q-G04: "11,471 of 16,639 listed tiles are present."
- Reference scan (`docs/knowledge/reports/04-reference-graph.md`, relation table and Code-vs-spec row 5): 14,459 of 16,523 listed tiles resolve across the 47 map folders. Exact-case and case-insensitive counts agree.

Report 01 adds a third figure that is not the same unit: 18,307 `.map` files in its content table and 18,309 in its census. The census is the file count on disk; the other two are counts of `[map]` lines in `global.cfg`. Report 04 Q-R05 asks which scope the spec used. The spec question itself reads "which listed tiles OMSI requires to exist", so the spec and the scan may be asking different things.

## Goal

One figure, with its definition, its scan date and its command, used in every page that cites it.

## Next

1. Define the figure in the report: listed tiles are the `[map]` lines of each map's `global.cfg`; present means the file exists under the map folder. State whether the case-sensitive or insensitive rule is used.
2. Re-run the count with a command that is documented, or committed (OPTS-108 covers committing the scanner).
3. Compare with the spec figure. Explain the difference (another install, another scope, or a per-map subset), or say it cannot be explained.
4. Update `global-cfg.md` Q-G04 with the new figure, its date and its scope. Close Q-R05 in a new report.
5. Explain the 18,307 and 18,309 difference from report 01 (shares the check with OPTS-107).

## Done when

- `global-cfg.md` Q-G04 gives one figure, with its date, its scope and its command.
- A new report closes Q-R05 and states the definition used.
- A reviewer re-runs the documented command and gets the same number.
- The explanation of the 18,307 and 18,309 difference is recorded (or referred to OPTS-107 with its command).

## Resolution (2026-11-29)

- **Presence (the scan's question):** 14,459 of 16,523 listed tiles are present in their map folder (2,064 missing); exact-case and case-insensitive agree. Command: `python3 scripts/install_counts.py --install "<OMSI_ROOT>" --tiles --date 2026-11-29`. Recorded in [report 01, Re-count](../../../knowledge/reports/01-installation-inventory.md#re-count-2026-11-29-iss-105-iss-107).
- **Requirement (the spec's Q-G04 question):** not answerable from files. The proxy (a missing tile named by a timetable, list, situation or Chrono text of its map) finds 0 of 2,064. Whether a route requires a listed tile stays open, needs an in-game test.
- **Spec figure:** `global-cfg.md` Q-G04 and Q-M09 in `tiles.md` now state the 2026-11-29 figures with scope and command. The 11,471 of 16,639 figure is kept only as "not reproduced"; the 36 coordinate mismatches reproduce, the 116 extra records do not.
- **18,307 and 18,309:** explained by scope (2 `.map` files lie outside `maps/`), see OPTS-107.
- **Q-R05 (report 04):** answered in part, the row now points to report 01.

Done-when:
- [x] `global-cfg.md` Q-G04 gives one figure, with its date, scope and command.
- [ ] A new report closes Q-R05: not done as a new file; the answer is in the report 01 section and the Q-R05 row points there.
- [ ] A reviewer re-runs the documented command: the command is committed (`scripts/install_counts.py`); a second run is still to be done by a reviewer.
- [x] The 18,307 and 18,309 difference is recorded (see OPTS-107).

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04) from this ticket, OPTS-107 and OPTS-108. Nothing here is decided; the owner takes the decisions. Figures are the 2026-11-29 re-count, as recorded in the Resolution above. Evidence pointers were read in this pass unless marked "unverified".

Open questions: 2.

### Q1. Does OMSI require any of the 2,064 listed tiles that are missing from their map folders?

- **(a) Keep the question open in `global-cfg.md` Q-G04 and test it in the game.** Benefit: the spec keeps the real unknown. Cost: a game run per map, and the tile list must be checked route by route. Risk: low; the spec already says "❓".
- **(b) Close Q-G04 as "presence figure only; requirement not determined", and move the requirement to a separate item.** Benefit: the page states only what was measured. Cost: one spec edit. Risk: a reader may take "present" as "required".
- **(c) Drop Q-G04.** Benefit: less clutter. Cost: loses a known gap. Risk: high; a missing tile could be a real crash or visual gap that nobody looks for.

- **Evidence:** `docs/src/formats/map/global-cfg.md:202` (Q-G04 row, read) states 14,459 of 16,523 present, 2,064 missing, and that no timetable, list, situation or Chrono file of the map names a missing tile. Ticket Resolution, "Requirement" bullet. Whether a route requires a tile: ❓ (as the spec itself says).
- **Recommendation: (b).** The measured figure is sound; the requirement question is not answerable from files, and the spec should say so plainly. **If the owner defers:** Q-G04 stays as it is now, which is already marked ❓; nothing breaks.
- **Owner needs to provide:** one in-game route check on a map with missing tiles (or a decision that the requirement question is not worth the game time).

### Q2. Who closes the remaining two checkboxes: a new report for Q-R05, and a second independent run of the committed command?

- **(a) Agent writes a short report closing Q-R05 and a reviewer re-runs `scripts/install_counts.py`.** Benefit: the ticket's Done-when is met. Cost: a reviewer run on an install.
- **(b) Accept the report 01 section as the closure of Q-R05 and drop the "new report" requirement.** Benefit: no new file. Cost: the Done-when text is changed.
- **Evidence:** ticket, Done-when lines 66-67 (unchecked); `scripts/install_counts.py` named in the Resolution.
- **Recommendation: (a) for the re-run, (b) for the report.** A new file adds little once report 01 holds the section. **If deferred:** the ticket stays `in-progress`; no effect on any figure.
- **Owner needs to provide:** a second run on the owner's install (the command is documented; the result should match 14,459 / 16,523).

### Decision order for this ticket
Q1 first, because it decides whether the spec's "required tiles" question belongs in the game test plan.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Close Q-G04 as "presence figure only; requirement not determined"; the requirement becomes its own item; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
  Follow-up: a new ticket is needed.
- **Q2.** Decision 2027-01-02: An agent repeats the committed command; the result goes into report 01's section, not a new report; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Blocked (2027-01-02)

2027-01-02 swarm b04: blocked, the second run of `scripts/install_counts.py` (decision 0095, OPTS-105 Q2) needs the OMSI install, which is not on this machine

- [x] Q-G04 gives one figure with date, scope and command, closed as "presence figure only; requirement not determined" (`22672f1c`); the requirement is [OPTS-355](OPTS-355-which-listed-map-tiles-omsi-requires.md).
- [x] Q-R05: answered in report 01's section; no new report (decision Q2).
- [ ] The repeat of the committed command, with the result added to report 01's section (expected 14,459 of 16,523).
