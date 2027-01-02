---
id: OPTS-096
type: epic
title: "Epic: opts-debugger, a development toolkit crate"
status: blocked
resolution: null
priority: low
severity: minor
milestone: M-0182
epic: null
blocked_by: []
relates_to: []
commits: [092d018b, 358b4bb0]
labels: []
created: 2026-11-26
updated: 2027-01-02
---

# OPTS-096: Epic: opts-debugger, a development toolkit crate

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-096 (owner request, 2026-11-26) |
| **Severity** | minor (development tooling; no player-visible change) |
| **Milestone** | [M-0182](../../../src/roadmap/phase-19/M-0182.md) (decision 0100) |
| **Status** | blocked: the server dump commands need a review before merge and no reviewer is named (owner decision 4 of 2026-11-26) |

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
   OPTS-095, and whether it is a binary, a library, or both); write the research document
   `docs/dev/research/opts-debugger-2026-11-26.md`. No code.
2. **Decisions:** the owner decides the scope and the placement from the research.
3. **Skeleton:** the crate and its first tool, with its budget at its measured size and a crate
   graph row, in the style of the other split crates.
4. **Tools:** the remaining tools, one per issue, as the research orders them.
   - **`escapes <logfile>` (done):** a sibling of `frames`. Reads a game log in the text format of
     `opts-logging` and tallies the rejected path escapes: the `opts_omsi_reader::escape` events
     that OPTS-109 emits as `WARN` (reference as written, directory it was resolved from). It prints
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

## Decision brief (2026-12-31)

**Number of open questions: 3.**

**Status check.** The crate exists: `crates/opts-debugger/Cargo.toml`. A grep over `crates/*/Cargo.toml` finds no other crate that depends on `opts-debugger`, so the "no game crate depends on it" rule holds (as checked here).

### Q1. Milestone assignment

The ticket says "none yet; to be assigned by the owner". Options: assign to an existing phase (the owner knows which), or leave it as a development tool with no milestone. **Recommendation:** assign it to the phase that owns development tooling, once the owner names it. Nothing in the code depends on the answer. **If the owner defers:** the work continues without a milestone.

### Q2. Reuse `opts-cli` for the client, or an own client?

- **A. Own client inside `opts-debugger`**, as the owner decided on 2026-11-26 (decision 3). Benefit: no dependency on the CLI; the crate stands alone. Cost: the protocol code is duplicated and must be kept in step with the server. Risk: drift between the two clients.
- **B. Reuse `opts-cli`**, as the research recommends. Benefit: no duplicate. Cost: the owner's decision is reversed. Risk: the CLI's own changes reach the debugger.

**Recommendation: A**, since the owner decided it; the research note's advice should be marked as superseded. The ticket's Research section says the code already follows A.

### Q3. Trace tool routing through `opts-bevy`

Decision 2 of 2026-11-26 already says the trace tool routes through `opts-bevy` for the trace types. The ticket's status still says this "needs settling". **Recommendation: record it as answered.**

**Also for the owner (not a question):** decision 4 says each server change that adds entity, resource or asset dumps needs a review before it merges. Who does that review is not named in the ticket. Owner needs to name the reviewer.

**Owner needs:** Q1 milestone; confirm Q2 (A) and Q3 (answered); name the reviewer for server changes.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Open on 2027-01-02, not decided. Recommendation: Assign it to the phase that owns development tooling; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: An own client inside `opts-debugger`; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q3.** Decision 2027-01-02: Answered: the trace types come through `opts-bevy`; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Decisions of 2027-01-02, round 2

Taken by the decision agent under the owner's advance authorisation, unless the line names the owner.

- **Q1.** Decision 2027-01-02: M-0182. Its page gets one line for the remaining tools of the epic. See [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md). Follow-up: this ticket.

## Blocked (2027-01-02)

2027-01-02 swarm b04: blocked, the server dump commands need a review before merge and no reviewer is named (owner decision 4 of 2026-11-26)

The milestone is M-0182 (decision [0100](../../../decisions/0100-owner-decisions-round-2-2027-01-02.md), Q1); its page names the remaining tools.

- Done-when 1 and 3 are met: the research document and the 2026-11-26 decisions exist, and no other `crates/*/Cargo.toml` depends on `opts-debugger`.
- Done-when 2: the crate and its graph row exist; `docs/dev/crate-budget.txt` no longer exists, so there is no budget entry.
- Not built: `bundle`, `timing`, `trace` and `client` are stub files of 4 to 5 lines; `entity.*`, `resource.*` and `asset.*` are listed in `opts-cli` and not implemented by the server (decision 4 of 2026-11-26 requires a review).
