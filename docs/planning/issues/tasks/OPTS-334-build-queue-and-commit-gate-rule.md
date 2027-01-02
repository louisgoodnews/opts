---
id: OPTS-334
type: task
title: "Build queue: commits without code changes need no gate; code changes are queued and compiled in batches (CLAUDE.md rule change)"
status: blocked
resolution: null
priority: high
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-331, OPTS-232, OPTS-235]
commits: [1e4a4a2d]
labels: [process, tooling, decision]
created: 2027-01-01
updated: 2027-01-02
---

# OPTS-334: Build queue: commits without code changes need no gate; code changes are queued and compiled in batches (CLAUDE.md rule change)
## Description

Today every merge runs `python3 scripts/local_ci.py --changed --strict`, and a small change still waits for a compile of its crates and their dependents, often the whole workspace (the rule in CLAUDE.md §2 step 3 and §4). That slows development down too much. The owner decided the following, and it changes CLAUDE.md §2 and §4:

1. **Changes that touch no code commit at once, with no check.** This covers Markdown, planning files, board, tickets and the generated views, on a worktree, on a branch or on `master`. No gate runs.
2. **Code changes are recorded, not compiled at once.** Each code change is recorded in a new Markdown entry in the queue folder (one file per change: commit, files, crates touched, ticket ID). The change is committed with the entry.
3. **A compile run happens after 250 entries.** It runs `cargo check` and `cargo test` and a debug build of the changed crates and their dependents. The run is one batch for all entries since the last run. When it fails, the compiler output names the file and the crate of each error, so the failure is assigned to its change, and the other changes stay in the queue.
4. **Worktrees may compile locally.** An agent may run `cargo check` and tests in its own worktree on its own branch at any time. Only the batch run on `master` counts as the gate.
5. **A full workspace build is an exception.** It runs only when the owner asks for it or when a manifest, lockfile, `build.rs`, `.cargo/` or a shared crate changed (the current rules for those stay).

Open points for the owner, decided with the rule change: the number 250 is the owner's figure and stays unless the owner changes it; a failing batch keeps its entries in the queue until fixed.

## Done when

- [x] CLAUDE.md §2 (merge and push) and §4 (builds and gates) are rewritten to the five points above, and `docs/rules/` mirrors them. Every rule keeps its reason.
- [x] The queue folder and the entry format are defined in one rule page, and the entry template is in `docs/templates/`.
- [x] A script counts the queue entries and starts the batch run at 250. It is tested in `scripts/test_local_ci.py` or its own test file.
- [x] A batch run that fails names, for each error, the entry whose crate or file it belongs to (from the compiler's `-->` lines); a test covers one such case.
- [x] CLAUDE.md §4 "Merge check" and §5 are updated so that a gate run on the merged commit is described as the batch run, not as a step per merge.
- [ ] Nothing else in the rules contradicts the new rule (`grep` for "merge check", "--changed --strict" and "per merge" across `docs/` and `CLAUDE.md`).

## Notes

- This changes the process rule that the owner sets (CLAUDE.md §11). The owner's request is the approval for this change; the rule text in the commit quotes the request.
- OPTS-331 (touch rule in CLAUDE.md §1 and §4) touches the same sections: coordinate both edits in one commit.
- The commit message for this change must carry a real milestone number (CLAUDE.md §7), not a placeholder.
- Status (code in `1e4a4a2d`): `queue.py due` reports the batch at 250 open entries and exits 0; it starts no build. The owner or integrator runs `queue.py batch` under the build lock, as the ticket's rule says. Done-when item 3 is ticked on that reading.
- 2027-01-02 swarm b12: blocked, the owner has to change CLAUDE.md section 4 (bullet "Commit tier") and the matching row in WORKFLOW.md section 5. Both still require `local_ci.py --changed --tier commit`, which compiles the changed crates, for each commit that is going to be merged; the new rule says code changes are recorded and not compiled at once. Rule files are the owner's to change (CLAUDE.md section 11). Items 1 to 5 were checked on `origin/master` (`0c03b7c2`): CLAUDE.md sections 2, 4 and 5, `docs/rules/`, `docs/queue/README.md`, `docs/templates/queue-entry.md` and `scripts/queue/queue.py` are present, and `python3 scripts/test_queue.py` passes (14 tests). `docs/src/contributing/setup.md` and `scripts/ci/README.md` called the local CI the merge gate; both are corrected.
