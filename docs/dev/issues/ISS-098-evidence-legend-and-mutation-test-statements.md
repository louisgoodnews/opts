# ISS-098: Reconcile the evidence legend and the "no mutation tests" statements

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-098 (knowledge hub strategy, 2026-11-27) |
| **Severity** | major (the hub's source policy depends on which mutation claims are valid) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | open, reported 2026-11-27; not started |

## Problem

The spec corpus contradicts itself on whether OMSI has been tested by mutation.

- `docs/src/formats/overview.md` line 15: "No mutation tests in OMSI have been run yet."
- `docs/src/formats/map/tiles.md` line 31 ("No mutation tests in OMSI have been run") and line 299 ("Not done: no mutation tests in OMSI").
- `docs/src/formats/textures.md` line 19: "No mutation test in OMSI has been run."

The same corpus cites mutation results as settled:

- `tiles.md` Q-M01 and Q-M02 (lines 269–270): "Confirmed by Mutation Kit 2".
- `textures.md` Q-TX01 and Q-TX03 (lines 190, 192): resolved by T204 and T205.
- `docs/src/architecture/coordinates.md` lines 16–24: mesh space "established conclusively through in-engine mutation testing (tests T01 and T02)".
- `docs/src/roadmap/README.md` lines 96–98 and `phase-1/M-0003.md` line 31: the mutation round is complete (2026-10-05 and 2026-10-08).

The legend in `overview.md` (lines 8–13) defines five evidence tags. Four more are in use: `[K]` (5 files), `[M]` (7 files), `[R]` (2 files) and `🌐` (17 files), counted by a literal search of `docs/src/formats` and `docs/src/architecture` for each tag. The terminology report (03 §4) defines `[M]` as "measured with repository tools", which differs from how the corpus uses it. The contradiction between the headers and the Q-resolutions was found in the strategy pass; the reports do not mention it.

## Goal

A reader can tell which OMSI claim rests on a recorded mutation test, and can follow the citation to its record. The overview's legend covers every tag used in the corpus, with the meanings in `docs/knowledge/strategy.md` §3.1.

## Next

1. Decide for each of the four stale sentences whether it is stale (the roadmap says the round is complete). Rewrite it to say what was tested, citing the Mutation Kit 2 test IDs.
2. Add `[K]`, `[M]`, `[R]` and `🌐` to the legend in `overview.md`, with the definitions of `strategy.md` §3.1. Keep the wording of the five existing tags.
3. Find where the Mutation Kit 2 results are recorded (test files, a kit record in `docs/dev/tasks/`, or an external record). Make each `T-ID` cited in the formats resolvable to such a record. If a result exists only in someone's notes, say so.
4. Rewrite the "Not done" line in `tiles.md` (line 299) to list the rows that are still open.

## Done when

- `grep -rn "no mutation test" docs/src` returns no sentence that contradicts a recorded Mutation Kit 2 result.
- The overview legend lists nine tags, and each tag used in `docs/src/formats` and `docs/src/architecture` appears in it.
- Every `T` test ID cited in `docs/src/formats` and `docs/src/architecture` can be found in a recorded result (the record path is written next to the ID or in the overview).
- A reviewer checks three sampled `[M]` claims against their records.
