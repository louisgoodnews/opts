---
id: OPTS-129
type: gap
title: "roadmap checked lines cite no commit hash (H01 extension, deferred)"
status: done
resolution: completed
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [311e3588]
labels: []
created: 2026-12-01
updated: 2026-12-25
---

# OPTS-129: roadmap checked lines cite no commit hash (H01 extension, deferred)

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-129 (split from [OPTS-025](OPTS-025-roadmap-hash-check.md), scope decision 2026-11-30) |
| **Severity** | minor (records) |
| **Milestone** | none: a records and tooling question for the owner |
| **Status** | done: the baseline is zero (`311e3588`, decisions [0036](../../../decisions/0036-roadmap-baseline-categories.md) and [0038](../../../decisions/0038-roadmap-baseline-remaining-27.md)); the extension of `09300cc8` stays unmerged |

## Problem

The board rule ([OPTS-025](OPTS-025-roadmap-hash-check.md), H01) is enforced: each `[x]` line of `docs/planning/BOARD.md` cites a commit hash git resolves. The checked lines of `ROADMAP.md` and of the milestone pages under `docs/src/roadmap/` carry no such check. An extension was written on `agent/iss025-hash` (`09300cc8`, codes `x-line-without-hash` and `x-line-hash-unresolved`) and was committed with `--no-verify`.

## Count (2026-11-30, tree `d1cd0fdb`)

- 1,610 checked lines in `ROADMAP.md` and `docs/src/roadmap/**/*.md` (203 files, 142 with checked lines).
- 1,526 cite no hex token; 4 cite hex tokens that do not resolve to a commit. **1,530** findings. The commit message of `09300cc8` says 1,529.
- Counted two ways: by running the branch's script from a scratch copy, and by a separate script over the same files. Both give 1,530.

## Why it is deferred

See the scope decision in OPTS-025. In short: extending the check now needs about 1,530 explanations or hashes; `ROADMAP.md` is canonical and its copies (the book's README and the phase checklists, made by `scripts/gen_roadmap_copy.py`) repeat its checked lines; and many roadmap lines are dated summaries, not one commit.

## Progress (decision 0032)

- Step 1 done in `ee3a8ddfab32331fd2400954f40c87856e01c2c0`: `roadmap_audit.py` H02 fails a checked roadmap line (`ROADMAP.md`, `docs/src/roadmap/**`) that cites no commit git resolves and is not in `docs/dev/roadmap-hash-baseline.txt`; H03 fails a baseline line that now has a hash or is gone. The baseline records 1,079 of 1,129 checked lines. `--write-roadmap-baseline` only shrinks it. The hash rule is shared with the board (`scripts/commit_hash.py`).
- Steps 2 to 7 are done (decisions [0036](../../../decisions/0036-roadmap-baseline-categories.md) and [0038](../../../decisions/0038-roadmap-baseline-remaining-27.md)). The ratchet is global, so the per-phase strict flag of step 4 was not needed. Closed by decision [0050](../../../decisions/0050-iss129-closed-by-the-roadmap-ratchet.md).

## Options for a later decision

1. Keep the board-only rule. Close this issue as "not extended".
2. Extend the check to `ROADMAP.md` only, after its checked lines are hashed or marked by the owner. The copies follow from the canonical file.
3. Extend to the milestone pages only, after their card-level completion is tied to commits.

Whichever is chosen, a known-exceptions file of this size is not the way to do it.

## Done when

- The owner chooses one of the options above, recorded here and on the board.
- If option 2 or 3 is chosen: `python3 scripts/roadmap_audit.py --check` passes with the new codes, and any exception is explained per line in `docs/dev/roadmap-audit-known.txt`.
- Step 2 progress (2026-12-02): baseline 1,079 -> 946 unhashed lines after the per-phase backfill of decision 0032 (eleven commits, `73e399b9` to `9c045f03`). Remaining lines are for step 3 (the coordinator's per-phase decision).
- Step 1 (2026-12-02, branch agent/roadmap-036): own-id and multi-id sub-items backfilled (M-0063 `7a864214`, M-0102 `4f9ed6a7`, M-0120 `55e3803c`, M-0023/M-0037 `3405f4fe`). Baseline 946 -> 940 unhashed lines.
- Step 2 (2026-12-02): scaffold or partial items backfilled: M-0018 `662ff481` (16 lines), M-0085 `6cdbd055` (8, a merge whose subject lists the reflections branch), M-0129 `e1e3a682` (9), M-0015 `438d6225` (7; subject names the scenery parsers). Baseline 940 -> 900.
- Step 3 (2026-12-02): bold index lines whose id has no commit. M-0132 cites `1e155242` (its subject names the crate stubs and the range M-0131 to M-0134); the M-0006 wiki line is a note. Kept as checklist lines, not noted, because roadmap_audit R01 needs a ROADMAP.md checklist entry for M-0000, M-0002, M-0003 and M-0133 (no commit describes M-0000, M-0001 to M-0005 or M-0133 by subject; the commit adding their files is the freeze commit 9d8771ad or ce39cd2d). Open: 8 rows (3 index files). Baseline 900 -> 895.
- Step 4 (2026-12-02): non-bold index lines (22 rows, 11 per file). 14 rows that cite ids no commit names are notes. Of the 8 without an id: the link normalization sweep (F-011) cites `8ab2a3db` (repairs 144 broken links; subject names the sweep's effect); the Pages branch, the parse_mesh unwrap and the 36 mdBook chapters have no commit by subject and are notes. Baseline 895 -> 873.
- Step 5 (2026-12-02): milestone sub-items citing another milestone (62 rows in 43 milestone pages). 31 rows take their own milestone's completion commit (file label; the milestone's Status row says done and a merge or closing commit names it; e.g. M-0063 is not complete, so its rows are notes). 31 rows are notes: the milestone is not complete (Status not done), or it has no completion commit (M-0094: its only named commit is a duplicate-ID reconcile, excluded by hand). Baseline 873 -> 811.
- Step 6, phase 0 (2026-12-02): the 2 id-less lines of M-0000 cite the freeze commit `9d8771ad` as a file-level hash (the commit that reconciled the page's status; its subject does not name the item, so the weakest evidence in the set). Baseline 811 -> 809.
- Step 6, phase 1 (2026-12-02): 50 id-less lines of milestones M-0001 to M-0012 cite a file-level hash: 3 the milestone's completion commit, 47 the freeze commit `9d8771ad` (no commit names these milestones; the freeze reconciled their status, so this is the weakest evidence in the set). Baseline 809 -> 759.
- Step 6, phase 2 (2026-12-02): id-less milestone lines of this phase cite a file-level hash (the milestone's completion commit, else the freeze or the crate-separation commit where none names the milestone; counts: phase 2 {'named': 84}). Baseline 759 -> 675.
- Step 6, phase 3 (2026-12-02): id-less milestone lines of this phase cite a file-level hash (the milestone's completion commit, else the freeze or the crate-separation commit where none names the milestone; counts: phase 3 {'named': 50}). Baseline 675 -> 625.
- Step 6, phase 4 (2026-12-02): id-less milestone lines of this phase cite a file-level hash (the milestone's completion commit, else the freeze or the crate-separation commit where none names the milestone; counts: phase 4 {'named': 188}). Baseline 625 -> 437.
- Step 6, phase 5 (2026-12-02): id-less milestone lines of this phase cite a file-level hash (the milestone's completion commit, else the freeze or the crate-separation commit where none names the milestone; counts: phase 5 {'named': 70}). Baseline 437 -> 367.
- Step 6, phase 6 (2026-12-02): id-less milestone lines of this phase cite a file-level hash (the milestone's completion commit, else the freeze or the crate-separation commit where none names the milestone; counts: phase 6 {'named': 1}). Baseline 367 -> 366.
- Step 6, phase 7 (2026-12-02): id-less milestone lines of this phase cite a file-level hash (the milestone's completion commit, else the freeze or the crate-separation commit where none names the milestone; counts: phase 7 {'named': 10}). Baseline 366 -> 356.
- Step 6, phase 8 (2026-12-02): id-less milestone lines of this phase cite a file-level hash (the milestone's completion commit, else the freeze or the crate-separation commit where none names the milestone; counts: phase 8 {'named': 23}). Baseline 356 -> 333.
- Step 6, phase 9 (2026-12-02): id-less milestone lines of this phase cite a file-level hash (the milestone's completion commit, else the freeze or the crate-separation commit where none names the milestone; counts: phase 9 {'named': 91}). Baseline 333 -> 242.
- Step 6, phase 10 (2026-12-02): id-less milestone lines of this phase cite a file-level hash (the milestone's completion commit, else the freeze or the crate-separation commit where none names the milestone; counts: phase 10 {'named': 44}). Baseline 242 -> 198.
- Step 6, phase 11 (2026-12-02): id-less milestone lines of this phase cite a file-level hash (the milestone's completion commit, else the freeze or the crate-separation commit where none names the milestone; counts: phase 11 {'named': 46}). Baseline 198 -> 152.
- Step 6, phase 12 (2026-12-02): id-less milestone lines of this phase cite a file-level hash (the milestone's completion commit, else the freeze or the crate-separation commit where none names the milestone; counts: phase 12 {'named': 18}). Baseline 152 -> 134.
- Step 6, phase 13 (2026-12-02): id-less milestone lines of this phase cite a file-level hash (the milestone's completion commit, else the freeze or the crate-separation commit where none names the milestone; counts: phase 13 {'named': 11, 'fallback': 6}). Baseline 134 -> 117.
- Step 6, phase 15 (2026-12-02): id-less milestone lines of this phase cite a file-level hash (the milestone's completion commit, else the freeze or the crate-separation commit where none names the milestone; counts: phase 15 {'named': 37}). Baseline 117 -> 80.
- Step 6, phase 999 (2026-12-02): id-less milestone lines of this phase cite a file-level hash (the milestone's completion commit, else the freeze or the crate-separation commit where none names the milestone; counts: phase 999 {'named': 17}). Baseline 80 -> 63.
- Step 6, phase 0 and 1 index lines (2026-12-02): the 12 index items of phases 0 and 1 (ROADMAP and the book copy, phase-0 and phase-1 READMEs) have no commit by subject (keyword search of the log), so they are notes. The Milestone file, Format specification and Move OMSI rows stay checklist lines (roadmap_audit R01). Baseline 63 -> 27 (remaining: M-0032, M-0070, M-0081, M-0128 milestone rows, no completion commit; index Tutorials row, phase 3; both out of the phase 0/1 review).
- Step 7 (2026-12-02, decision 0038, branch agent/roadmap-038): the last 27 unhashed lines closed. 8 R01 rows take the file-level freeze hash `9d8771ad` (label `(file: ...)`); 3 Tutorials & Examples index rows and 16 milestone rows (M-0032, M-0070, M-0081, M-0128) with no completion commit become notes. Baseline 27 -> 0. Commit hash: see the BOARD line.
