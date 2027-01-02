---
id: OPTS-098
type: task
title: "Reconcile the evidence legend and the \"no mutation tests\" statements"
status: blocked
resolution: null
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [e9e30085, df796fd5]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-098: Reconcile the evidence legend and the "no mutation tests" statements

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-098 (knowledge hub strategy, 2026-11-27) |
| **Severity** | major (the hub's source policy depends on which mutation claims are valid) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: no record of any Mutation Kit test ID is in the repository, so Done-when 3 and 4 cannot be met |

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

## Resolution (2026-11-29, docs only)

Done on `agent/iss098-legend`:

- **Legend.** `overview.md` "How to read a spec" now defines the 11 tags in use in `docs/src/formats` and `docs/src/architecture`: the five existing tags (wording unchanged) plus `[K]`, `[M]`, `[R]`, `🌐`, `📖` and `[I]`. It adds a paragraph on what `[M]` rests on. `📖` and `[I]` are not in `strategy.md` §3.1, which defines nine tags.
- **Headers.** `overview.md` line 15, `map/tiles.md` line 31 and `textures.md` line 19 now say: "mutation results cited where a test ID is given; the records are not in the repository". `tiles.md` line 299 ("no mutation tests in OMSI") now lists the open Open-Question rows instead.
- **Q-resolutions.** Unchanged. The only contradiction they have with the legend is listed below.
- **Records searched.** `docs/`, `tests/`, `crates/`, and the kit folders `~/Dokumente/opts-mutation-kit` and `opts-mutation-kit-2` (both absent), plus the log path `/tmp/opts-mutation-run/` cited in `x.md:294` and `o3d.md:320` (absent). Found: citations, the task prompts `docs/dev/tasks/Second Mutation Kit*.md` and `Mutation-Test Execution Pass*.md`, a code comment at `crates/opts-omsi-map/src/formats/map/tile/spline.rs:21`, and roadmap checkboxes. **No result record exists for T01–T12, T204 or T205 in the repository.** Test IDs found in the corpus: T01, T01B, T02, T03, T04, T05, T06, T07, T08, T10, T11, T12, T204, T205, plus named variants such as `T12_x_ref_material`.

### Left for the owner

1. **Records.** Find the Mutation Kit 1 and 2 results (outside the repository) and either add them, or cite where they are kept. The `/tmp/opts-mutation-run/` citations in `x.md:294` and `o3d.md:320` point to a path that no longer exists.
2. **`[M]` without test IDs.** `tiles.md` Q-M01, Q-M02, Q-M03 and lines 140, 142, 153 cite Mutation Kit 2 with no test ID. The legend's rule says `[M]` needs one. The owner decides whether to add IDs or demote the claims to `❓`.
3. **Page-level "no mutation tests" lines.** These pages say no mutation test was run for their own format. They do not cite a result, so they are not contradicted by a record, but the overview's old claim was global. Owner decides whether each is still accurate: `map/lists.md:32, 328`; `map/global-cfg.md:25, 215`; `text/misc-types.md:37, 255`; `map/timetables.md:41, 306`; `text/texture-cfg.md:21, 134`; `text/vehicles/vehicle-corpus-audit.md:26`; `text/sco-sli-audit.md:27, 221`; `text/vehicles/script-sets.md:19`; `text/scenery-scripts.md:19`; `text/vehicles/predefined-variables.md:19`; `wav.md:19`.
4. **Architecture pages claim the round is complete.** `architecture/coordinates.md` lines 16–24 say mesh space was "established conclusively" by T01/T02. The roadmap (`roadmap/README.md:96–98`, `phase-1/M-0003.md:31, 54`) says the round is complete. Neither is backed by a record in the repository.
5. **`[M]` meaning differs.** `architecture/ai-traffic.md:11`, `minimap-path-recognition.md:9` and `articulation-physics.md` use `[M]` for "measured with the tools of this repository" (the meaning in the terminology report 03 §4). The formats use it for a Mutation Kit result. `strategy.md` §3.1 follows the formats.
6. **`[R]` meaning differs.** `architecture/ai-vehicle-config.md:11` and `bus-script-integration.md:12` use `[R]` for "observed in a run". `strategy.md` §3.1 and the legend define it as a field-report item with an R-number.
7. **`[S]` and `[C]` in the `.osc` guide.** `text/vehicles/osc-guide.md:13` defines `[S]` as "a format spec" and `[C]` as "a corpus script". The overview defines `[S]` as a sample statistic.
8. **Strategy §3.1 is missing two tags.** `📖` and `[I]` are used in the corpus but not defined there. The strategy says it defines "all nine" tags, so it needs an update.
9. **`🌐` collision.** Sixteen `## 🌐 Community Cross-Check` headings and `🌐 Global Metadata`/`🌐 [global_strings]` headings use the icon as a section marker, not as the evidence tag. The overview now says so. Owner decides whether to change the heading icon.
10. **Duplicate ID.** `map/tiles.md` has two rows named Q-M08 (the `.prt`/`.surf` row and the water-file row). **Done 2027-01-01:** the `.prt`/`.surf` row is Q-M11 (Q-M10 is the resolved `[spline]` row); references in the glossary updated. See `docs/dev/research/opts-098-legend-2027-01-01.md`.
11. **Not done.** The Done-when check "a reviewer checks three sampled `[M]` claims against their records" cannot be done until item 1 is resolved.

## Check (2027-01-01)

Against the "Done when" list (report: `docs/dev/research/opts-098-legend-2027-01-01.md`, §5):

- [x] No sentence contradicts a recorded result: met mechanically, because the repository holds no record to contradict. The page-level lines stay (item 3).
- [ ] The overview legend lists nine tags and each tag used in `formats` and `architecture` appears in it. **Open:** the legend lists eleven; `✅`, `📈` and `[P]` in architecture pages are not listed. Owner decides (report §4, items 7–8).
- [ ] Every `T` test ID is found in a recorded result. **Open:** no record in the repository (item 1).
- [ ] A reviewer checks three sampled `[M]` claims against their records. **Open:** depends on item 1.

Status stays in progress. Not closed: the owner questions in the report §4 are open.

## Decision brief (2026-12-31)

### Q1. Records of the Mutation Kit 1 and 2 results.

No result record for T01 to T12, T204 or T205 exists in the repository (ticket, Resolution, "Records searched"). The citations point to a path that no longer exists (`/tmp/opts-mutation-run/`, cited at `x.md:294` and `o3d.md:320`, per the ticket).

Options:
- (a) The owner finds the results outside the repository and adds them, or cites where they are kept. Benefit: the `[M]` claims become checkable. Cost: owner time. Risk: the results may not exist.
- (b) Demote the claims that have no record to ❓. Benefit: the docs stop claiming tests that cannot be shown. Cost: some known facts become "unverified". Risk: a reader may think the fact is less sure than it is.
- (c) Both: demote now, restore the tag when a record is found.

Recommendation: (c). Owner provides: the records, or the decision to demote.

### Q2. `[M]` claims without test IDs (tiles.md Q-M01 to Q-M03 and lines 140, 142, 153).

The legend rule says `[M]` needs a test ID (ticket Left for owner, item 2). Options: add IDs (needs item 1), or demote to ❓. Recommendation: demote until Q1 is answered.

### Q3. Stale "no mutation tests" and "round is complete" lines.

Four architecture and roadmap claims say different things (ticket items 3 and 4; `docs/src/architecture/coordinates.md:16-24`, `docs/src/roadmap/README.md:96-98`, `docs/src/roadmap/phase-1/M-0003.md:31`). Options: (a) soften the architecture claim to what a record shows; (b) keep it and cite a record. Recommendation: (a), because no record is in the repository.

### Q4. Fix the duplicate Q-M08 row and the `[M]` meaning in three architecture pages.

Trivial: the duplicate ID in `docs/src/formats/map/tiles.md` (ticket item 10). And `[M]` means "measured with repository tools" in three architecture pages versus a Mutation Kit result in the formats (ticket item 5). Recommendation: fix the duplicate now; decide the `[M]` meaning once (the formats' meaning is the majority and `strategy.md` §3.1 follows it).

### Q5. The 🌐 heading icon.

Sixteen headings use 🌐 as a section marker, not as the evidence tag (ticket item 9). Owner decides whether to change the heading icon. Recommendation: leave it, since the overview now says so.

If the owner defers: the legend is fixed, but the records question and the `[M]` claims stay as they are.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **R1.** Decision 2027-01-02: Demote each `[M]` claim without a record to ❓, and restore it when the record is found; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **R2.** Decision 2027-01-02: Demote Q-M01 to Q-M03 and lines 140, 142 and 153 to ❓ in the same way; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **R3.** Decision 2027-01-02: Reword each line to say what that page tested; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **R4.** Decision 2027-01-02: Soften them to what a record shows; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **R5.** Decision 2027-01-02: `[M]` means a Mutation Kit test and `[R]` an item of the field report, nothing else. "Measured with our tools" and "observed in a run" become a new tag `[T]`, defined in the overview. The `[M]` in `org.md:21` ("observed in-game") becomes ❓ until the run is named; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **R6.** Decision 2027-01-02: Relabel to the overview meanings; a spec is cited by a link, not by `[S]`; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **R7.** Decision 2027-01-02: Add them with the definitions that the three pages give: read or measured, estimate, proposal; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **R8.** Decision 2027-01-02: Update `strategy.md` and the ticket to the real number, including the tags added by R5 and R7; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **R9.** Decision 2027-01-02: Keep the icon and the legend note; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **R10.** Decision 2027-01-02: Confirm Q-M11; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Blocked (2027-01-02)

2027-01-02 swarm b04: blocked, no record of any Mutation Kit test ID is in the repository, so Done-when 3 and 4 cannot be met

- The owner has to add the Mutation Kit 1 and 2 results or name where they are kept.
- The decisions R1 to R10 of [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md) (demotions, new tag `[T]`, legend and strategy text) are **not applied yet**; that part is documentation work that needs no records.
