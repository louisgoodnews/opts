# 0090: A crate with 40 or more dependents is shared; a change to it runs the whole workspace

- **Status:** accepted
- **Date:** 2026-12-27
- **Decided by:** the decision agent of `agent/gate-open-items`, under the owner's blanket acceptance of 2026-12-27
  (CLAUDE.md changes that make the build and verification faster or more modular are accepted without sign-off)
- **Scope:** `scripts/ci/selection.py` (`SHARED_DEPENDENTS`); `CLAUDE.md` section 4; `scripts/ci/README.md`; OPTS-232
- **Supersedes:** the threshold of 30 chosen in the hand-back `docs/dev/research/gate-select-handback.md`

## Context
`selection.py` widens a change to a shared crate (many transitive dependents) to the whole workspace of 133
members. The threshold of 30 was a first guess. The hand-back asked the owner to measure it.

## Measurement
Counted from the workspace manifests with `selection.dependents` (no cargo run), on this branch:

| Threshold | Shared crates | Packages per change, mean over the 133 crates |
| :--- | :--- | :--- |
| 10 | 65 | 66.9 |
| 20 | 55 | 57.8 |
| 30 (before) | 55 | 57.8 |
| **40 (chosen)** | **19** | **31.3** |
| 50 | 7 | 23.5 |
| 60 | 3 | 21.1 |
| no widening (closure only) | 0 | 19.5 |

The 19 crates shared at 40: `opts-types` (68 dependents), `opts-omsi-reader` (62), `opts-omsi-scan` (61),
the other `opts-omsi-*` readers, `opts-script-canvas`, `opts-wav`, `opts-omsi`, `opts-model`, `opts-l10n`,
`opts-bevy-core`, `opts-core` (40). No crate has between 20 and 29 dependents, so 20 and 30 give the same set.
The hand-back gave 33 crates at 30; this count gives 55 for the same threshold. The cause of the difference is not
established (the graph read here is this branch's manifests).

## Decision
- `SHARED_DEPENDENTS = 40`.
- The closure (a changed crate and every crate that depends on it, transitively) is never narrowed by the
  threshold. A higher threshold only runs fewer packages in the wide case, and no dependent is skipped at any value
  in the table. The threshold is a safety margin for a graph the manifests may miss; it is not what selects a dependent.

## Consequences
- A change to the 36 crates with 30 to 39 dependents runs their closure (31 to 40 packages) instead of the whole
  workspace. Mean width drops from 57.8 to 31.3 packages.
- The 19 foundation crates still run the whole workspace.
- Measured wall time of the selected run against the full workspace is still not measured (owner: no full gates).
