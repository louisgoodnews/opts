# 0038: How the remaining 27 unhashed roadmap lines are closed

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | coordinator, on the decision 0036 step reports |
| **Scope** | `docs/dev/roadmap-hash-baseline.txt`; ROADMAP.md, `docs/src/roadmap/**` and the book copy |

## Context
Decision 0036 took the unhashed roadmap baseline from 946 to 27 lines (`3f17aa31` on `agent/roadmap-036`, merged into `master` as `2a646087`). OPTS-129 stays open until the baseline is zero. The 27 lines fall into three groups:

- 8 checklist rows that `roadmap_audit` R01 requires: the Milestone file (M-0000), the Format specification milestones (M-0001, M-0002, M-0003, M-0005) and Move the OMSI Parsers (M-0133), in ROADMAP.md, the book copy and the phase 0/1 READMEs. R01 needs a checklist entry for each, so these cannot become notes.
- 3 index rows for Tutorials & Examples (phase 3), in ROADMAP.md, the book copy and the phase 3 README.
- 16 milestone-page rows with no completion commit: M-0032 (2 rows), M-0070 (4), M-0081 (4), M-0128 (6).

## Options and decision, per group
- R01 checklist rows (8): they keep their checkbox, because R01 requires it. They take the freeze commit `9d8771ad` as a file-level hash, the same weakest-evidence proxy that decision 0036 used for M-0001 to M-0012. Chosen.
- Tutorials & Examples index rows (3): no commit names tutorials by subject, the rule that decision 0036 applied to other index items. They become notes without a checkbox. Chosen.
- Milestone rows with no completion commit (16): the milestone is not complete (its Status row is not done) or has no commit that completes it. A freeze commit does not show completion of an open item, so these become notes, as in decision 0036 step 5. Chosen.

## Consequences
After these changes the baseline is zero and OPTS-129 can close. The only hashes that rest on a file-level proxy are the 8 R01 rows, and their line labels say so. If a later review finds a completion commit for M-0032, M-0070, M-0081 or M-0128, the note can take that hash and the milestone's status can move to done in the same change.

## Notes
- Implemented on `agent/roadmap-038` (2026-12-02): see the OPTS-129 step 7 note for the commit; the baseline is zero.
- Implementation was pending on `agent/roadmap-038`: the 16 milestone rows and 3 tutorial rows become notes; the 8 R01 rows gain the `9d8771ad` label; the baseline file is shrunk with `--write-roadmap-baseline`; ROADMAP.md is regenerated into the book copy with `gen_roadmap_copy.py`. Then `roadmap_audit.py --check`, `test_roadmap_audit.py` and `check_links.py` must pass, and OPTS-129 closes.
