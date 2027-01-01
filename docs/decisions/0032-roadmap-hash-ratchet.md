# 0032: The commit-hash rule extends to the roadmap as a ratchet, then is backfilled per milestone

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | coordinator, on the OPTS-129 research recommendation (option a, as a ratchet) |
| **Scope** | OPTS-129; `scripts/roadmap_audit.py`; ROADMAP.md and `docs/src/roadmap/**/*.md` |

## Context
Decision 0003 kept the hash rule on the board and filed OPTS-129 for the roadmap. Measured on the current tree: 1,079 strict `- [x] ` roadmap lines have no resolvable commit hash; 205 of the 238 that cite a milestone id have a commit whose subject names the id; 840 cite no id.

## Options
a. Backfill milestone by milestone, then extend the rule. Chosen, as a ratchet.
b. A known-exceptions list for the 1,079 lines. Rejected: one explanation per line adds little.
c. Keep board-only and close OPTS-129 as not extended. Rejected: leaves the gap.

## Decision
Option a, in steps: (1) add a roadmap check that fails only on new unhashed `- [x] ` lines against a recorded baseline; (2) backfill the id-matched lines per milestone, each on its own branch with its own gate; (3) the id-less lines are decided per phase by the coordinator, on research; (4) a phase at zero unhashed lines becomes strict and leaves the baseline; (5) OPTS-129 is closed when the last phase is strict.

## Consequences
The baseline file records today's 1,079 lines once; it only shrinks.

## Notes
- Step 1 implemented in `ee3a8ddfab32331fd2400954f40c87856e01c2c0` (`agent/roadmap-ratchet`): H02 and H03 in `scripts/roadmap_audit.py`, the ratchet in `scripts/roadmap_hash_ratchet.py`, the shared hash rule in `scripts/commit_hash.py`, tests in `scripts/test_roadmap_audit.py`. Baseline: `docs/dev/roadmap-hash-baseline.txt`, 1,079 unhashed lines of 1,129 checked (50 cite a hash git resolves).
- Step 2 (backfill of id-matched index lines, branch `agent/roadmap-backfill`): baseline 1,079 -> 946 lines (133 lines now cite a hash), one commit per phase group: `73e399b9` (phase-10), `73b2e3ec` (phase-11), `cd12ed1a` (phase-13), `fc4d4c3b` (phase-15), `90366b2a` (phase-2), `d8933b2c` (phase-3), `bb23c662` (phase-4), `057eab82` (phase-5), `4d8292b8` (phase-8), `37c312a4` (phase-9), `9c045f03` (phase-999). Scope: bold `- [x] **` item lines in `ROADMAP.md`, `docs/src/roadmap/README.md` and the phase `README.md` files whose single milestone id has a master commit naming it, or whose multi-id line has one commit naming all ids. Not backfilled: milestone-page sub-items that cite another id (57 lines, plus 6 unmatched), non-bold index lines, lines whose only commit is a scaffold or partial commit (M-0015, M-0085, M-0129), and the M-0037/M-0023 multi-id lines (no single commit names both). Left for step 3.
