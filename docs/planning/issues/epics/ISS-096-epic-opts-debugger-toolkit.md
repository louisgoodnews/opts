---
id: ISS-096
type: epic
title: "Epic: opts-debugger, a development toolkit crate"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [092d018b, 358b4bb0]
labels: []
created: 2026-11-26
updated: 2026-12-25
---

# ISS-096: Epic: opts-debugger, a development toolkit crate

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-096 (owner request, 2026-11-26) |
| **Severity** | minor (development tooling; no player-visible change) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | in progress: the crate has the `frames` and `escapes` tools (`092d018b`, `358b4bb0`); further tools, the server dump commands and the done-when items remain |

## Problem

The project has development and debugging tools spread over several places: the logging crate
`opts-logging`, the control protocol and its client, `opts-cli`, `opts-tools`, the scripts under
`scripts/`, and the examples and probes in several crates. There is no single crate that collects
the tools a developer uses to inspect and debug a running session. The owner asked for one:
`opts-debugger`, a toolkit crate for development.

## Goal

A development toolkit crate, `opts-debugger`, that developers use while working on the game. It
is not part of the game's runtime: no game crate depends on it, and it is not shipped as part of
the game.

## Stages

Research: `docs/dev/research/opts-debugger-2026-11-26.md` (merged). The stages below follow it.

1. **Research (this stage):** inventory the existing development tools and their overlap; decide
   the scope of the toolkit; decide the placement (the crate graph rule, the Bevy routing rule of
   ISS-095, and whether it is a binary, a library, or both); write the research document
   `docs/dev/research/opts-debugger-2026-11-26.md`. No code.
2. **Decisions:** the owner decides the scope and the placement from the research.
3. **Skeleton:** the crate and its first tool, with its budget at its measured size and a crate
   graph row, in the style of the other split crates.
4. **Tools:** the remaining tools, one per issue, as the research orders them.
   - **`escapes <logfile>` (done):** a sibling of `frames`. Reads a game log in the text format of
     `opts-logging` and tallies the rejected path escapes: the `opts_omsi_reader::escape` events
     that ISS-109 emits as `WARN` (reference as written, directory it was resolved from). It prints
     the count, the distinct references with their counts, and the directories, as a table
     (default) or `--format csv`. It only reads the log; it writes nothing. The event carries no
     source file, so the directories are not grouped by file. Pure parsing in
     `crates/opts-debugger/src/escapes`; tests in `crates/opts-debugger/tests/escapes.rs` use
     synthetic lines only.

## Decisions (2026-11-26, owner)

1. **Placement:** a new crate, `opts-debugger` (not subcommands of `opts-tools`).
2. **Trace tool and Bevy:** the trace tool routes through `opts-bevy` for the trace types, as the Bevy rule allows.
3. **Client:** an own client inside `opts-debugger`; `opts-cli` is not reused. The protocol code is duplicated and must be kept in step with the server.
4. **Server work:** the entity, resource and asset dump commands are part of this epic, as a later stage. They change the game's control server, so each such change needs a review before it merges.
5. **Bundle contents:** logs, crash reports, timing and frame files, and screenshots. The control token is never included. Screenshots can show personal data, so the bundle must say so in its manifest.

## Done when

- The research document exists, and the owner has decided its scope and placement.
- The crate exists with a budget entry at its measured size and a crate-graph row.
- No game crate depends on `opts-debugger`; the cycle and Bevy rules hold (grep).

## Research (2026-12-24)

[Research note](../../../dev/research/iss096-2026-12-24.md). `opts-debugger` exists with the `frames` and `escapes` tools; the research doc's advice to reuse `opts-cli` conflicts with owner decision 3 (own client), which the code follows. The owner needs to settle that and the trace routing.
