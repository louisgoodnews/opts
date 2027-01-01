---
id: OPTS-338
type: task
title: "Take the template's book in docs/src; move the OPTS book to its own folder"
status: backlog
resolution: null
priority: high
severity: null
milestone: null
epic: OPTS-152
blocked_by: [OPTS-337]
relates_to: [OPTS-333]
commits: []
labels: [structure, template, docs]
created: 2027-01-01
updated: 2027-01-01
---

# OPTS-338: Take the template's book in docs/src; move the OPTS book to its own folder
## Description

The owner's answer (2027-01-01): the template's structure is taken 1:1, so `docs/src` holds the template's book
(150 files). The OPTS book (519 files, the mdBook with the project pages) moves out of `docs/src`. Decision
0059 D2 (`docs/src` stays the OPTS book) is superseded by this change and needs a note in a new decision record.
35 references in workflows and scripts name `docs/src` and must follow the move.

## Done when

- [ ] A decision record supersedes 0059 D2 and names the new folder for the OPTS book.
- [ ] The OPTS book is moved with `git mv` (history kept); the template's `docs/src` book is in place.
- [ ] Every reference to `docs/src` in `.github/workflows/`, `scripts/`, `CLAUDE.md`, `docs/rules/` and the
      roadmap generator (`scripts/gen_roadmap_copy.py`) points to the new folder; milestone links from the
      roadmap are rewritten.
- [ ] The book builds (`mdbook build` of the OPTS book) and the link check passes.
- [ ] The merge check of CLAUDE.md section 4 passes on the commit.

## Notes

- Blocked by OPTS-337 so that the test move and the book move are not in one change.
- The template's book content is not copied into OPTS; only its folder layout is taken. The OPTS text stays.
