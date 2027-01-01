# 0003: The commit-hash rule stays on the board; the roadmap extension is OPTS-129

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-11-30 |
| **Decided by** | coordinator, on a research and count (owner asked to pursue the scope question) |
| **Scope** | OPTS-025, `scripts/roadmap_audit.py` H01 |

## Context
The H01 rule (a checked board line cites a commit that git resolves) is on master. An unmerged branch commit (09300cc8) extended it to `ROADMAP.md` and the milestone pages. On the current tree that fails on 1,530 unexplained lines, and the commit was made with `--no-verify`.

## Options
1. Extend to the roadmap now, with a large known-exceptions file. Rejected: about 1,530 explained exceptions add little.
2. Keep the rule on the board; file the roadmap extension as OPTS-129 with the count. Chosen.

## Decision
Option 2. The branch commit 09300cc8 is not merged. OPTS-129 is open.

## Consequences
The roadmap pages can still carry checked lines without commit hashes until OPTS-129 is done.
