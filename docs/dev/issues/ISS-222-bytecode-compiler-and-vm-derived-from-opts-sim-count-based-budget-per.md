# ISS-222: Bytecode compiler and VM derived from `opts-sim`, count-based budget, per-handler fault isolation

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0202](../../src/roadmap/phase-22/M-0202.md) |
| **Status** | in progress 2026-12-27: branch `agent/iss222` from `origin/master`; owner accepted the strategy 2026-12-25; depends on ISS-221 (done). |
| **Area** | scripting language, runtime, editor |
| **Strategy item** | T3 in [219-strategy.md](../research/opts-scripting/219-strategy.md), section 5 |

## Summary

Bytecode compiler and VM derived from `opts-sim`, count-based budget, per-handler fault isolation. Decisions D1 to D8 of the strategy are accepted (2026-12-25).

## Depends on

- ISS-221

## Acceptance criteria

- Acceptance A2 and A3 pass.
- Follows `CLAUDE.md`: agent worktree, every cargo call under `flock /home/user/opts-build.lock`, no attribution in commits.

## Clean-room note

The language is OPTS's own. No OMSI script syntax or text is used (ADR-0002).
