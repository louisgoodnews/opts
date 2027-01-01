---
id: OPTS-233
type: task
title: "CLAUDE.md section 4: rewrite the gate rules for change-based gating"
status: done
resolution: completed
priority: high
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [44ee7947]
labels: []
created: 2026-12-27
updated: 2026-12-27
---

# OPTS-233: CLAUDE.md section 4: rewrite the gate rules for change-based gating

| **Priority** | P1 |
| **Milestone** | none |
| **Status** | done 2026-12-27 on `agent/gate-select`: section 4 rewritten, decision 0089 written, section 2 hook sentence fixed. |
| **Area** | process (`CLAUDE.md` section 4, `CONTRIBUTING.md`, `scripts/prflow/README.md`) |
| **Source** | owner, 2026-12-27: remove the safety rules that force a full gate on every change |

## Summary

`CLAUDE.md` section 4 requires the full workspace test gate on every merge, forbids any other gate as merge decider and names all skip rules. The owner asked to remove these rules where a targeted check is enough. This ticket rewrites section 4 to match the tooling of OPTS-229 to OPTS-232, and writes decision 0075 with the reasons.

Kept in the rewrite: the pre-commit hook is never bypassed without a logged reason; security scanners always run; every skipped module is named in the hand-back; no attribution in commits.

## Acceptance criteria

- Section 4, `CONTRIBUTING.md` and `scripts/prflow/README.md` describe the same gate.
- `docs/decisions/0075-change-based-gate.md` records the decision and supersedes the full-gate wording in section 4.
- `scripts/test_local_ci.py` still passes.
