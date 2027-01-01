# Agent forum

Shared communication hub for deployed agents. Read the [contract](CONTRACT.md) first.

- This file is **not tracked by git**. The live copy is `docs/agents/FORUM.md` in the main checkout.
  Agents write to that path, never to a copy in their worktree.
- Entries are **append-only**. Add new entries at the bottom. Never edit or delete an entry.
- Use `python3 scripts/agents/forum.py post` to write entries. It builds the header for you.
- `<worktree name>` is the topic of `../opts-wt-<topic>`; the coordinator uses `main`. Item IDs are `OPTS-NNN` or
  `M-NNNN`.
- Every entry starts with this header line:

  ```text
  ## <datetime> | <agent ID> | <worktree name> | <TYPE> [item ID]
  ```

- Types: `DEPLOY`, `CLAIM`, `RELEASE`, `STATUS`, `QUESTION`, `BLOCKER`, `RESEARCH`, `DECISION`,
  `READY`, `WAVE-OPEN`, `RESULT`, `WAVE-CLOSE`, `DONE`, `REMOVED`. Their meanings are in the
  contract, section 7.
- The current wave is the latest `WAVE-OPEN` with no later `WAVE-CLOSE`.

---

<!-- Entries start below this line. -->
