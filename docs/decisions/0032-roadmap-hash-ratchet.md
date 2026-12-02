# 0032: The commit-hash rule extends to the roadmap as a ratchet, then is backfilled per milestone

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | coordinator, on the ISS-129 research recommendation (option a, as a ratchet) |
| **Scope** | ISS-129; `scripts/roadmap_audit.py`; ROADMAP.md and `docs/src/roadmap/**/*.md` |

## Context
Decision 0003 kept the hash rule on the board and filed ISS-129 for the roadmap. Measured on the current tree: 1,079 strict `- [x] ` roadmap lines have no resolvable commit hash; 205 of the 238 that cite a milestone id have a commit whose subject names the id; 840 cite no id.

## Options
a. Backfill milestone by milestone, then extend the rule. Chosen, as a ratchet.
b. A known-exceptions list for the 1,079 lines. Rejected: one explanation per line adds little.
c. Keep board-only and close ISS-129 as not extended. Rejected: leaves the gap.

## Decision
Option a, in steps: (1) add a roadmap check that fails only on new unhashed `- [x] ` lines against a recorded baseline; (2) backfill the id-matched lines per milestone, each on its own branch with its own gate; (3) the id-less lines are decided per phase by the coordinator, on research; (4) a phase at zero unhashed lines becomes strict and leaves the baseline; (5) ISS-129 is closed when the last phase is strict.

## Consequences
The baseline file records today's 1,079 lines once; it only shrinks.

## Notes
- Step 1 implemented in `ee3a8ddfab32331fd2400954f40c87856e01c2c0` (`agent/roadmap-ratchet`): H02 and H03 in `scripts/roadmap_audit.py`, the ratchet in `scripts/roadmap_hash_ratchet.py`, the shared hash rule in `scripts/commit_hash.py`, tests in `scripts/test_roadmap_audit.py`. Baseline: `docs/dev/roadmap-hash-baseline.txt`, 1,079 unhashed lines of 1,129 checked (50 cite a hash git resolves).
