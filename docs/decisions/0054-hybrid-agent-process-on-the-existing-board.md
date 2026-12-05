# 0054: Agent process: the starter contract on the existing board

- **Status:** accepted
- **Date:** 2026-12-05
- **Decided by:** the project owner ("option 2", then "yes" to the hybrid); recorded by the coordinator
- **Research:** the triage of the open milestones (read-only, 2026-12-05) and the audit of
  `scripts/roadmap_audit.py` and `scripts/pre-commit`
- **Supersedes:** none
- **ADR:** none

## Context

The starter's planning system generates `BOARD.md` from per-item files, and its rules use pull
requests and squash merges. This repository keeps a hand-written `docs/dev/BOARD.md`, checked by the
pre-commit hook through `scripts/roadmap_audit.py`, and merges agent branches fast-forward into
`master` (CLAUDE.md section 2). Porting the audit into a generator is a separate, multi-day job.

## Decision

1. The batch deployment runs the starter's coordinator contract (`docs/agents/CONTRACT.md`): deploys,
   claims, build waves, the forum (`docs/agents/FORUM.md`, untracked, main checkout) and the
   `DEC`-style records written here as `docs/decisions/NNNN-*.md`.
2. Work items are the milestone IDs of `docs/dev/BOARD.md` (`M-NNNN`). They are not converted to
   the starter's item files.
3. Worktrees follow CLAUDE.md: `../opts-wt-<topic>` on branch `agent/<topic>`, not the contract's
   `worktrees/` folder.
4. Delivery: each item is rebased onto `master`, gated, and fast-forward merged into `master` by the
   coordinator, then pushed, as the owner asked. No pull requests.
5. The port of the audit to the generated board continues in its own worktree in parallel. The board
   switches once the port passes `scripts/roadmap_audit.py` and the hook.

## Consequences

- Agents keep the repository's hook and gates; no check is disabled.
- The gate for each item is `cargo test --workspace --all-features --no-fail-fast` plus the hook's
  checks, run in the item's wave turn.
- Items with a missing acceptance section get one written by the agent before code starts.
