---
id: OPTS-228
type: task
title: "Sweep every doc in the repository for stale wording"
status: done
resolution: completed
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [1c88595a]
labels: []
created: 2026-12-25
updated: 2026-12-25
---

# OPTS-228: Sweep every doc in the repository for stale wording

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | none (documentation hygiene; CLAUDE.md section 10) |
| **Status** | done: sweeps merged (`1c88595a`, the sweep branches, and the status sweep on this branch) |
| **Area** | documentation |

## Summary

Every document in the repository is checked against the current state of the code, scripts and roadmap. Stale wording is corrected in the same change. Stale means one of:

- a claim the code, scripts or roadmap contradicts (a count, a status, a version, a crate name, a command);
- a dead link or a reference to a file, script or item that no longer exists;
- a process that the repository no longer uses (for example a merge gate that is not the local CI, or a retired tool);
- a status line that disagrees with `docs/planning/BOARD.md` or the milestone file.

Historical records are not rewritten. Architecture decisions (`docs/src/adr/`, `docs/decisions/`) keep their text; only their status line is corrected if it is wrong.

`CLAUDE.md` is out of scope: it is the owner's rules file.

## Acceptance criteria

- Each doc area has a list of findings with the file and line, and each finding is either fixed or recorded with the reason it stays.
- `python3 scripts/check_links.py`, `scripts/roadmap_audit.py --check` and `scripts/gen_roadmap_copy.py` pass after the sweep.
- `python3 scripts/local_ci.py --fast` exits 0.
- The full local CI passes on the merged commit before the change reaches `master`.

## Clean-room note

Documentation work only. No OMSI binary or asset is read (ADR-0002).
