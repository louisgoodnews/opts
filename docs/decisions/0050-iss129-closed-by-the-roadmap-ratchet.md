# 0050: OPTS-129 is closed as extended through the roadmap hash ratchet; the parallel rule in 09300cc8 is not merged

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-03 |
| **Decided by** | the coordinating session, on a read-only research report (agent `a65e8d48`), verified in `scripts/roadmap_audit.py`, `scripts/roadmap_hash_ratchet.py` and `docs/dev/roadmap-hash-baseline.txt` |
| **Scope** | [OPTS-129](../planning/issues/gaps/OPTS-129-roadmap-x-line-hash.md), [decision 0032](0032-roadmap-hash-ratchet.md) |

## Context

The priority list (item 8) said OPTS-129 was deferred and that extending the checked-line hash rule to `ROADMAP.md` and the milestone pages produced 1,530 findings. That count predates the ratchet. Step 1 of decision 0032 (`ee3a8ddf`) is in master, the later steps are done, and the baseline file has no entries. The audit reports no unhashed roadmap lines. Commit `09300cc8`, which is not in master, adds a second rule with its own codes and was committed with `--no-verify`.

## Decision

1. OPTS-129 is closed as extended through the ratchet (decision 0032, option a).
2. `09300cc8` is not merged. Merging it would add a second rule that duplicates H02.
3. The stale "Steps 2 to 5 are open" line in the OPTS-129 Progress section is corrected: steps 2 to 7 are done, and the ratchet is global, so the per-phase strict flag of step 4 was not needed.
4. Priority item 8 is closed.

## Open

- Whether to delete the `09300cc8` branch is left to the owner. It is not merged in any case.
