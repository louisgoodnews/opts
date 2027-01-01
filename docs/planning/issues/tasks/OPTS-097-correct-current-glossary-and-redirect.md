---
id: OPTS-097
type: task
title: "Correct the current glossary and redirect it to the knowledge hub"
status: done
resolution: completed
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [55707aaa]
labels: []
created: 2026-11-27
updated: 2026-12-25
---

# OPTS-097: Correct the current glossary and redirect it to the knowledge hub

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-097 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (documentation; wrong definitions in a public page) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | done: glossary corrected and redirected (`55707aaa`, docs only) |

## Problem

`docs/src/glossary.md` has wrong and stale entries, broken links and an unresolvable DDD pointer. The audit in `docs/knowledge/reports/03-terminology-audit.md` §2 lists about 27 rows; the most serious are:

- `.osc`: says parsing is a future goal. A lexer, compiler and VM exist in `opts-sim`, and the spec is 🟢.
- `nom`: "used for `.sco`, `.sli`, `.hof`". No manifest depends on `nom`.
- `binrw`: "used for `.o3d`". Not in any manifest or `Cargo.lock`.
- Z-up: "used by OMSI". Mesh space is Y-up, left-handed, with +Z forward (`docs/src/architecture/coordinates.md`).
- OMSI: expanded as "Omnibus Simulator", dated 2011. ADR-0002 calls the target OMSI 2 "Omnibus Simulator 2".
- Plugin, Bundle, System and Workspace rows describe the wrong thing (03 §2).

Broken or wrong links (03 §3): row 4 (`docs/roadmap/` does not exist), row 15 (`coordinates.md` is at `architecture/`), row 3 (DDD points to `vision.md`; the definition is in `introduction.md`).

## Goal

The current glossary no longer says anything the repository contradicts, every link resolves, and the page points to the hub. The replacement entries are written by the hub's domain phase, not by this issue.

## Next

1. Correct each row of 03 §2 in place, citing the spec or code location that settles it. Remove a row if the term has no OMSI or OPTS meaning.
2. Fix the four links of 03 §3 (rows 3, 4, 15 and the unlinked `ADR-0002` and `ADR-0001` text).
3. Add a banner at the top that links to `docs/knowledge/README.md`. The hub README exists; the banner is the redirect.
4. Do not add new entries in this issue.

## Done when

- [x] Every row of 03 §2 is corrected or removed, and each correction names its source in the commit message (55707aaa).
- [x] `grep -n "future goal" docs/src/glossary.md` returns nothing; the `nom` and `binrw` rows are gone.
- [x] Every relative link in `docs/src/glossary.md` resolves (checked with a script: 0 missing targets, 0 missing anchors).
- [x] The banner link to `../knowledge/README.md` resolves.
- [ ] A reviewer reads the diff against 03 §2 and §3 and confirms each row.

Checks run on 2026-11-29: `python3 scripts/knowledge_check.py --check` reports no finding in `docs/src/glossary.md`; its three findings are in `reports/03-terminology-audit.md` (lines 40 and 88 quote old link targets as text) and `glossary/omsi-files.md` line 925 (`.mp3`). `python3 scripts/check_links.py` reports 7 broken links, none in `docs/src/glossary.md` (in BOARD.md, OPTS-108, report 03, and ADR-0016).
