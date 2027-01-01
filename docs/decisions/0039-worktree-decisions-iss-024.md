# 0039: Worktree decisions for OPTS-024: the merged and clean worktrees are removed, the rest are kept with their reasons

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | coordinator, on research by agent |
| **Scope** | OPTS-024; `agent/residual`, `agent/bellow`, `agent/doors`; every registered worktree at the time of the cleanup; the `git worktree prune` step |

## Context
OPTS-024 asked for three things: decide `agent/residual` (`4a353125`, recorded as not on master); commit or discard the dirty bellow and doors trees; run `git worktree prune`. Decision 0037 already fixed the rule (remove only worktrees that are merged into master and clean; delete branch references only for merged branches).

The research found that the premise is out of date:

- `4a353125` (`agent/residual`) is an ancestor of master. It adds two test files under `crates/opts-game/tests/trailer_joint_bellow/`. Master already contains it, so the branch held nothing unique.
- `7a05a6ae` (`agent/bellow` and `agent/doors`, the same commit) is an ancestor of master. It adds two lines to `docs/src/roadmap/phase-11/M-0115.md`.
- No worktree is registered for the bellow or doors paths any more, so there is no dirty tree to commit or discard. Whatever untracked files those trees held cannot be recovered from git (as 0037 already notes).
- The `git worktree list` before cleanup showed 15 entries. One was a detached worktree of the scratch detector work, outside the `agent/` naming.

## Options and decision
Each worktree was classified with `git worktree list`, `git status --short` and `git branch --merged master`. Actions were taken with non-force commands only (`git worktree remove`, `git branch -d`). Nothing was forced and no stash was used.

**Removed (merged into master and clean):**

| Worktree | Branch | Merged | Clean | Action |
| :--- | :--- | :--- | :--- | :--- |
| `opts-wt-roadmap-036` | `agent/roadmap-036` | yes | yes | worktree removed; branch deleted (was `3f17aa31`) |
| `opts-wt-roadmap-backfill` | `agent/roadmap-backfill` | yes | yes | worktree removed; branch deleted (was `e865fca9`) |
| `opts-wt-roadmap-ratchet` | `agent/roadmap-ratchet` | yes | yes | worktree removed; branch deleted (was `513debff`) |
| `opts-wt-m0170-bystops` | `agent/m0170-bystops` | yes | yes | worktree removed; branch deleted (was `ab1f65c9`) |

**Branches deleted with no worktree (merged into master):**

| Branch | Tip | Action |
| :--- | :--- | :--- |
| `agent/residual` | `4a353125` | deleted with `-d`; commit stays on master |
| `agent/bellow` | `7a05a6ae` | deleted with `-d`; commit stays on master |
| `agent/doors` | `7a05a6ae` | deleted with `-d`; commit stays on master |

**Kept, with the reason for each (four kinds):**

1. *Merged but dirty (tracked changes or staged work). Kept.*
   - `opts-wt-roadmap-038` (`agent/roadmap-038`): 13 files staged against its HEAD (`b594c04f`, the same as master), 33 insertions and 56 deletions. It includes `ROADMAP.md`, decisions 0036 and 0038, and the hash baseline. Git refused the non-force removal, and the refusal was correct. **Owner review needed:** decide whether the staged content is wanted (commit it on a fresh branch) or discarded.
   - `opts-wt-fmt-drift` (`agent/fmt-drift`): modified Rust files in `opts-bevy` and `opts-consist-plan`. Formatting drift; keep until its owner decides.
   - `opts-wt-iss-057-steering` (`agent/iss-057-steering-too-strong`): modified `Cargo.lock`.
   - `opts-wt-iss-078-omsi` (`agent/iss-078-gate-omsi-test`): modified `opts-world-load` traffic files.
   - `opts-wt-m0027-audio` (`agent/m0027-audio`): modified `docs/src/roadmap/phase-4/M-0027.md` and an untracked `audio_curves.rs` test.
   - `opts-wt-scenery-dpi` (`agent/scenery-dpi`): staged changes in `opts-bevy` (host callbacks, `stop_board`).
2. *Unmerged and dirty. Kept.*
   - `opts-wt-iss033-test-support` (`agent/iss033-test-support`): not an ancestor of master; modified and deleted files in `opts-catalogue-service` and `opts-game`. Unmerged work is never removed under 0037.
3. *Merged, with only untracked files. Kept.*
   - `opts-wt-fuzz-run` (`agent/fuzz-run`) and `opts-wt-fuzz-tile-crash` (`agent/fuzz-tile-crash`): each has an untracked `fuzz/Cargo.lock`. Under 0037, "clean" means no uncommitted files, so these are kept. The lock file may be regenerated; the owner decides whether to commit or delete it.
4. *Not an agent branch. Kept.*
   - `/mnt/nvme2n1/nvme2n1p1/louisgoodnews/Dokumente/opts-scratch/detector/wt` (detached at `dc5837f9`, on master): untracked `crates/opts-omsi/examples/`. It is outside the `agent/` branch scheme, so it is left to its owner.

**Not changed:** `agent/fuzz-readers`, `agent/iss006-fuzz`, `agent/iss-078-gate-wiring-test`, `agent/roadmap-decisions-2`, `agent/roadmap-fixes` and `agent/roadmap-parity` are merged into master but have no worktree. They are outside OPTS-024's list and were not touched.

`git worktree prune` was run first. It removed no metadata because no worktree was missing its directory.

## Consequences
- Worktrees: 15 registered before cleanup, 12 after it (the main checkout, the detector worktree, the nine kept `agent/` worktrees including `roadmap-038`, and this session's worktree).
- Branch references: `agent/roadmap-036`, `agent/roadmap-backfill`, `agent/roadmap-ratchet`, `agent/m0170-bystops`, `agent/bellow`, `agent/doors` and `agent/residual` are gone. Their commits remain on master.
- The dirty trees above stay until their owners decide. Each of them is a separate follow-up, and OPTS-024 does not cover them.
- After any test run in a remaining worktree, touch its crate sources first (CLAUDE.md section 4), because the removed worktrees changed the shared target directory.

## Notes
- The hook for this commit runs cargo, so the commit went through the lock wrapper `seq-run.sh`. The wrapper is not on `PATH`; it was used from its scratch location `/mnt/nvme2n1/nvme2n1p1/louisgoodnews/Dokumente/opts-scratch/work/seq-run.sh`.
- The `agent/residual` and bellow/doors commits were not built in this decision. They are already on master, where the full gate applies.
- OPTS-024 stayed open until the owner decided the `roadmap-038` tree and the other kept worktrees. Owner decision 2026-12-21: merge them into `master` and remove the worktrees. Done: the seven already-merged worktrees were removed; `agent/opts-gui-out-of-bevy` was merged (`0beb4d49`, full gate exit 0, 4014 passed) and its worktree removed. The `roadmap-038` tree was not in the worktree list on 2026-12-21, so no worktree of it remained to merge.
