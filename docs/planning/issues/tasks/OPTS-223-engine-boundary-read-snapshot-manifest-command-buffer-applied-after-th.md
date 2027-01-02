---
id: OPTS-223
type: task
title: "Engine boundary: read snapshot, manifest, command buffer applied after the set, sorted"
status: backlog
resolution: null
priority: medium
severity: null
milestone: M-0202
epic: null
blocked_by: [OPTS-222]
relates_to: []
commits: []
labels: []
created: 2026-12-25
updated: 2027-01-02
---

# OPTS-223: Engine boundary: read snapshot, manifest, command buffer applied after the set, sorted

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Status** | open: no branch or commit yet; owner accepted the strategy 2026-12-25; depends on OPTS-222. |
| **Area** | scripting language, runtime, editor |
| **Strategy item** | T4 in [219-strategy.md](../../../dev/research/opts-scripting/219-strategy.md), section 5 |

## Summary

Engine boundary: read snapshot, manifest, command buffer applied after the set, sorted. Decisions D1 to D8 of the strategy are accepted (2026-12-25).

## Depends on

- OPTS-222

## Acceptance criteria

- Acceptance A5 passes.
- Follows `CLAUDE.md`: agent worktree, every cargo call under `flock /home/user/opts-build.lock`, no attribution in commits.

## Clean-room note

The language is OPTS's own. No OMSI script syntax or text is used (ADR-0002).

## Host surface note (decided 2026-12-27, by the agent)

Recorded in [OPTS-221](OPTS-221-checker-static-types-with-inference-object-kind-ownership-declared-out.md), section "Decisions", item 2. For this ticket:
- The manifest is the single source. `crates/opts-script-lang/src/check/catalogue.rs` is generated from it.
- Must supply: `throttle` unit and range; the type of `position` and of `walk_toward`'s first parameter; the return type of `nearest`; the meaning of a typed handle (216 #2) once it is chosen.
- Writes: only manifest outputs (D4). `throttle` is listed as one.
- Until this ticket: the placeholders in `catalogue.rs` stay as they are.

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket, OPTS-221 and the strategy note. The strategy's decisions D1 to D8 are accepted (2026-12-25). The open items are four host-surface values and the dependency status.

**Stale dependency (verified).** The ticket says it depends on OPTS-222. OPTS-222 is `status: done` (its ticket file). The frontmatter still lists it as blocked; the owner can clear the block.

### Question 1. Unit and range of `throttle`

OPTS-221 says `throttle` is a float write, declared output only, with no unit in the catalogue. **Options:** (A) a fraction from 0.0 to 1.0; (B) percent from 0 to 100. **Recommendation: (A)**, the usual form for a pedal, and it matches the way the controller takes input (not verified in code by me). **If the owner defers:** the checker keeps `throttle` as `Unknown`.

**Owner provides:** the unit.

### Question 2. Types of `position`, `walk_toward` and the return type of `nearest`

All three are `Unknown` in `crates/opts-script-lang/src/check/catalogue.rs` (per OPTS-221). **Recommendation:** take the types from the manifest this ticket creates, with the handle choice in Question 3. **Owner provides:** nothing beyond Question 3, unless the owner wants a specific type.

### Question 3. Typed handle for `nearest` and `position`

OPTS-221 puts this after OPTS-223 (decision 216 #2). **Options:** (A) a typed handle (a wrapper that names the object kind) (recommended): the checker can then refuse a person handle where a vehicle handle is meant; (B) a plain id. **Risk of (B):** the checker cannot check ownership. **Owner provides:** the choice.

### Question 4. Manifest as the single source

OPTS-221 item 4 already decides that the catalogue is generated from the manifest (OPTS-223). No question. Listed for the record.

**If the owner defers:** the placeholders in `catalogue.rs` stay and the checker stays permissive on these values.

**Evidence gaps.** The catalogue file was not re-read by me.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: `throttle` is a fraction from 0.0 to 1.0; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q2.** Decision 2027-01-02: The types come from the manifest of this ticket; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q3.** Decision 2027-01-02: A typed handle; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q4.** Decision 2027-01-02: The manifest is the single source; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
