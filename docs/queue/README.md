# Build queue

The build queue records code changes and compiles them in batches. It implements CLAUDE.md sections 2 and 4
(OPTS-334, owner request 2027-01-01). The tool is [scripts/queue/queue.py](../../scripts/queue/queue.py); its
tests are [scripts/test_queue.py](../../scripts/test_queue.py).

## The rule

1. A commit that changes no code (Markdown only) is committed at once, with no check.
2. A commit that changes code gets one entry in `docs/queue/entries/`. The entry is committed right after the
   code commit, on the same branch, so a merge carries both. Nothing is compiled for it yet.
3. The batch run starts when **250** entries are open (`THRESHOLD` in the tool, the owner's figure). It runs
   `cargo check`, `cargo test` and a debug build of the changed crates and their dependents, one batch for all
   open entries.
4. Worktrees may compile and test at any time on their own branch. Only the batch run on `master` counts as the gate.
5. A full workspace build runs only when the owner asks, or when a manifest, lockfile, `build.rs`, `.cargo/` or
   a shared crate changed.

A failing batch keeps its entries open until the failure is fixed. `explain` names, for each error of the
compiler, the entry whose file or crate it belongs to; that entry owns the fix. A fix is a code change, so it
gets an entry of its own.

## Commands

| Command | What it does |
| :--- | :--- |
| `python3 scripts/queue/queue.py add [REV]` | Writes the entry of commit REV (default HEAD). A Markdown-only commit gets no entry (`--force` records it anyway). |
| `python3 scripts/queue/queue.py count` | Prints the number of open entries. |
| `python3 scripts/queue/queue.py due` | Exit 0 at 250 or more open entries, else exit 1. |
| `python3 scripts/queue/queue.py batch` | Prints the batch plan and its commands. It runs no cargo. |
| `python3 scripts/queue/queue.py explain FILE` | Assigns the errors of a cargo output file to the entries. |
| `python3 scripts/queue/queue.py seal [NAME]` | After a passing batch: lists the open entries in `batches/NAME.md`. |

The batch commands are run under the build lock (CLAUDE.md section 4), for example
`python3 scripts/locked.py cargo check -p opts-a -p opts-b`.

## Entry format

File name: `<UTC timestamp>-<short commit hash>.md`, for example `20270101T120000Z-ef65d5ed.md`. The entry
template is [docs/templates/queue-entry.md](../templates/queue-entry.md). Fields, one per line:

- `commit`, `short`, `branch`, `recorded`, `subject`: the code commit and when it was recorded.
- `tickets`: every `OPTS-NNN` in the commit message, or `none`.
- `crates`: the crate folders under `crates/` the commit touched, or `none`.
- `workspace`: `yes` when a Rust or manifest file outside every crate changed (the batch then runs the workspace).
- `files`: every path of the commit, as a list.

The crate of `crates/<name>/...` is `<name>`. The batch plan reads the dependencies from `crates/*/Cargo.toml`
and uses the folder name as the package name (`-p`). In this repository all 134 folders equal their package
names (checked 2027-01-01); a crate whose names differ must be fixed before its batch plan is trusted.

## Batch records

`batches/NAME.md` lists the entries of a passed batch (`- list:`). An entry counts as open until a batch
record lists its file name. The records are committed like entries.
