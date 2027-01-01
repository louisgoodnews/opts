# 0036: How the remaining 946 unhashed roadmap lines are closed

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | coordinator, on the step 3 classification (decision 0032) |
| **Scope** | `docs/dev/roadmap-hash-baseline.txt`; ROADMAP.md and `docs/src/roadmap/**` |

## Context
After step 2 (decision 0032), 946 checked roadmap lines have no resolvable commit hash. They fall into categories: milestone sub-items that mention another milestone (62); own-id sub-items (3); non-bold index lines (22); lines whose item has only a scaffold or partial commit (40); multi-id lines (3); bold index lines whose id has no commit (13); and id-less lines (764 in milestone pages, 39 in index and phase READMEs).

## Options and decision, per category
- Milestone sub-items citing another milestone (62): they are references, not the item's completion. The sub-item takes its own milestone's completion hash. No per-line lookup. Chosen.
- Own-id sub-items (3): backfill with the commit that names the id. Chosen.
- Non-bold index lines (22): 14 cite ids that no commit names; rewrite as notes without a checkbox. The other 8 are reviewed by hand. Chosen.
- Scaffold or partial commits (40): backfill with the named feature commit (M-0018 `662ff481`, M-0085 `6cdbd055`, M-0129 `e1e3a682`); M-0015 `438d6225` after a check. Chosen.
- Multi-id lines (3): backfill with `3405f4fe`, the commit that names both ids. Chosen.
- Bold index lines whose id has no commit (13): a hash by hand where a commit clearly describes the item, otherwise a note. Chosen.
- Id-less lines (803): per milestone page, one completion hash from the file's own id where a commit names it (703 lines in 108 files). This is a file-level proxy, labelled as such in the line. Phases 0, 1 and 13 files without a commit are reviewed by hand. Chosen.

## Consequences
Per-line evidence is weaker for sub-items and id-less lines; the label says so. The baseline shrinks to zero only when every category above is closed; then OPTS-129 closes.

## Notes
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
- Step 7 (2026-12-02): decision 0038 implemented on `agent/roadmap-038` (the 27 remaining lines; baseline 27 -> 0). Commit: see OPTS-129.

