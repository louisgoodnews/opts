# ISS-226: Editor MVP: L2 editing buffer and opts-gui view with the eight features of strategy section 3

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0202](../../src/roadmap/phase-22/M-0202.md) |
| **Status** | in progress 2026-12-27 on `agent/iss226-editor-mvp`: L2 buffer slice first; ISS-224 (T5, Run/Stop) is open, so features 6 and the Bevy view are open. Depends on ISS-220 (done `f14ab98b`), ISS-224 (open), ISS-225 (done `4b658d1c`). |
| **Area** | scripting language, runtime, editor |
| **Strategy item** | T7 in [219-strategy.md](../research/opts-scripting/219-strategy.md), section 5 |

## Summary

Editor MVP: L2 editing buffer and opts-gui view with the eight features of strategy section 3. Decisions D1 to D8 of the strategy are accepted (2026-12-25).

## Depends on

- ISS-220, ISS-224, ISS-225

## Acceptance criteria

- Acceptance A8 passes; the problems list shows T2 diagnostics.
- Follows `CLAUDE.md`: agent worktree, every cargo call under `flock /home/user/opts-build.lock`, no attribution in commits.

## Clean-room note

The language is OPTS's own. No OMSI script syntax or text is used (ADR-0002).
