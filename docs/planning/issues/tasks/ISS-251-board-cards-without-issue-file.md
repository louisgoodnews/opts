---
id: ISS-251
type: task
title: "Board cards without an issue file, and when BOARD.md becomes generated"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0182
epic: ISS-152
blocked_by: []
relates_to: [ISS-250]
commits: []
labels: []
created: 2026-12-31
updated: 2026-12-31
---

# ISS-251: Board cards without an issue file, and when BOARD.md becomes generated

## Description

The template generates `BOARD.md` from the issue files. OPTS keeps its board hand-written
([decision 0093](../../../decisions/0093-template-structure-adopted.md)), because the board holds text that is
nowhere else. Counted on 2026-12-31 in `docs/planning/BOARD.md`: 373 checklist lines, 225 of them without an
`ISS` number, 92 of these not closed. The other way round, 61 issue files are not named on the board.

Until this is settled, the status of an issue stands in up to three places: the frontmatter, the **Status** row
of its table and the board line. `planning.py check` compares the first two only.

## Done when

- [ ] The open cards without an issue number are sorted: a milestone card stays a milestone, any other card gets an
      issue file with its text.
- [ ] The guessed frontmatter values are reviewed (list: `python3 scripts/planning/migrate_issues.py report`).
- [ ] The **Status** rows of the tables are removed or generated, so that a status stands in one place.
- [ ] A decision says whether `BOARD.md` becomes generated, what happens to its definitions, rules and changelog,
      and how `scripts/roadmap_audit.py` reads the board then.
