# ISS-105: Re-count the map tiles that exist and fix the spec figure

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-105 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (one figure in a draft spec; affects every map-level claim that cites it) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | open, reported 2026-11-27; not started |

## Problem

Two figures for the same thing disagree.

- Spec: `docs/src/formats/map/global-cfg.md` line 202, Q-G04: "11,471 of 16,639 listed tiles are present."
- Reference scan (`docs/knowledge/reports/04-reference-graph.md`, relation table and Code-vs-spec row 5): 14,459 of 16,523 listed tiles resolve across the 47 map folders. Exact-case and case-insensitive counts agree.

Report 01 adds a third figure that is not the same unit: 18,307 `.map` files in its content table and 18,309 in its census. The census is the file count on disk; the other two are counts of `[map]` lines in `global.cfg`. Report 04 Q-R05 asks which scope the spec used. The spec question itself reads "which listed tiles OMSI requires to exist", so the spec and the scan may be asking different things.

## Goal

One figure, with its definition, its scan date and its command, used in every page that cites it.

## Next

1. Define the figure in the report: listed tiles are the `[map]` lines of each map's `global.cfg`; present means the file exists under the map folder. State whether the case-sensitive or insensitive rule is used.
2. Re-run the count with a command that is documented, or committed (ISS-108 covers committing the scanner).
3. Compare with the spec figure. Explain the difference (another install, another scope, or a per-map subset), or say it cannot be explained.
4. Update `global-cfg.md` Q-G04 with the new figure, its date and its scope. Close Q-R05 in a new report.
5. Explain the 18,307 and 18,309 difference from report 01 (shares the check with ISS-107).

## Done when

- `global-cfg.md` Q-G04 gives one figure, with its date, its scope and its command.
- A new report closes Q-R05 and states the definition used.
- A reviewer re-runs the documented command and gets the same number.
- The explanation of the 18,307 and 18,309 difference is recorded (or referred to ISS-107 with its command).
