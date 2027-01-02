---
id: OPTS-063
type: task
title: "The crate-graph rule that only three crates may depend on Bevy"
status: blocked
resolution: null
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-11-25
updated: 2027-01-02
---

# OPTS-063: The crate-graph rule that only three crates may depend on Bevy

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-063 (local register: [issues-2026-11-18](../../../audit/issues-2026-11-18.md)) |
| **Severity** | major (architecture decision) |
| **Milestone** | none; owner decision needed before any code |
| **Status** | blocked: the owner must apply the Bevy rule text of decision 0098 to `CLAUDE.md` section 9, `standards.md` and `CONTRIBUTING.md`. |

## Problem

The crate graph (`docs/src/architecture/crate-graph.md`, rule 4) says that only `opts-bevy`,
`opts-gui` and `opts-game` may declare the `bevy` dependency. The split work of OPTS-061 and OPTS-062
creates crates that need Bevy types (`Component`, `Resource`, `Handle<Image>`, the `Transform` of a
moved module), so they break the rule:

- `opts-scene-trace` and `opts-spatial-zones` (earlier split, commit `87bf161b` on the M-0103 branch)
- `opts-light-quality`, `opts-audio`, `opts-main-camera` (OPTS-061 branch)

The rule's intent (a small set of crates touches the engine) is sound, but splitting the crates that
hold Bevy-facing code needs a decision: amend the rule, or route Bevy through one facade crate.

## Options for the owner

1. **Amend rule 4.** Allow a leaf crate to depend on `bevy` when it holds Bevy-facing types or systems
   and nothing else of the engine. State the list of such crates in the rule. Simplest; the rule then
   documents what is already true.
2. **One facade crate.** A single crate (for example `opts-bevy-types`) declares `bevy` and re-exports
   what the leaf crates need; the leaf crates depend on the facade, not on `bevy`. This keeps the
   literal rule, but the facade is itself a Bevy dependency with a wider surface, and the leaf crates
   still compile against Bevy's types. It moves the exception into a crate instead of removing it.
3. **Keep the Bevy-facing code in `opts-bevy`.** Revert the split of the Bevy-facing modules; keep only
   the pure modules (no `bevy` in their code) out. This needs the budget room from elsewhere.

## Recommendation (not decided)

Option 1, with the list of exempt crates written into rule 4 and the reason (Bevy types only, no
engine logic). Option 2 adds a crate whose only job is to be an exception; it hides the dependency
rather than stating it.

## Next

1. The owner chooses an option and amends rule 4 in `docs/src/architecture/crate-graph.md` (the rule
   text and the list). No code changes before that.
2. If option 2 or 3: a follow-up issue for the facade crate or the revert, with its own budget and
   merge plan.
3. Then the OPTS-061 branch can be committed and merged, with its crate-graph rows checked against the
   amended rule (`scripts/crate_graph.py --check` checks the table, not the rule text).

## Affected branches

- `agent/iss-061-split-opts-bevy` (uncommitted, Cargo.lock regenerated with `cargo metadata`)
- `agent/m0103-ai-inputs` commit `87bf161b` (scene trace and spatial zones)

## Owner decision (2026-11-25)

Approved: the shared game-state crate `opts-game-state` (OPTS-064 stage 2) depends on `bevy` directly, because its types derive Bevy traits. Rule 4 is to be amended to list the exempt crates (Bevy-facing types only, no engine logic). The amendment itself is a docs change and is not yet made.

## Research (2026-12-24)

[Research note](../../../dev/research/iss063-2026-12-24.md).

Option 1 is in effect: rule 4 names the exempt crates, with `opts-bevy-core` as the facade; `opts-ambient-occlusion` and `opts-anti-alias` declare `bevy` and are on no exempt list.

## Decision brief (2026-12-31)

### Q1. Amend rule 4 to name the exempt crates (option 1 is approved but not written).

Approved: option 1, and the shared game-state crate may depend on `bevy` (owner decision 2026-11-25, ticket lines 73-75). The ticket says the amendment "is not yet made" (line 75). The research says option 1 "is in effect" (`docs/dev/research/iss063-2026-12-24.md`, as quoted in the ticket at line 81). These two statements disagree.

I could not find rule 4's text by grep in `docs/src/architecture/crate-graph.md` (unverified whether the text is in another page). Owner checks: whether the amendment is written, and where.

Options:
- (a) Write the amendment now, with the exempt list. Benefit: the rule matches the crates. Cost: one docs edit. Risk: low.
- (b) Keep the rule unwritten. Benefit: none. Cost: the graph and the rule disagree. Risk: the rule checker (`scripts/crate_graph.py --check`, which checks the table, not the rule text, per ticket line 66) passes while the rule is wrong.

Recommendation: (a).

### Q2. Two crates declare `bevy` and are on no list: `opts-ambient-occlusion` and `opts-anti-alias`.

The crate graph says both are "Bevy render components only" (`docs/src/architecture/crate-graph.md:160-161`, verified). Neither is on an exempt list, as the research says (ticket line 81).

Options:
- (a) Add both to the exempt list (Bevy-facing types only, no engine logic). Benefit: matches the approved option 1. Cost: a list entry. Risk: two more exempt crates. Their depends include `opts-bevy` (line 161), so they would also be in the OPTS-095 cycle check.
- (b) Route them through the facade `opts-bevy-core` (OPTS-127). Benefit: the rule holds literally. Cost: a code change in two crates. Risk: build work.

Recommendation: (a), for the reason of option 1, and check the cycle rule of OPTS-095 first.

### Q3. Owner decision needed: does the amendment name the reason per crate?

Recommendation: yes, as the ticket asks (line 44).

If the owner defers: the OPTS-061 branch cannot merge with a clean crate graph check (ticket line 66).

Owner provides: yes to (a) and the reason text for each exempt crate.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Rule 4 names the crates that declare Bevy. `crate-graph.md` already does; the other three places are aligned by the owner; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: Neither crate goes on the list; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q3.** Decision 2027-01-02: Yes, the rule gives one reason per crate; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Close-out (2027-01-02)

2027-01-02 swarm b02: blocked, only the owner may change the rule text. Rule 4 in `docs/src/architecture/crate-graph.md` names the crates that declare Bevy (checked against `crates/*/Cargo.toml`: `opts-bevy-core`, `opts-bevy`, `opts-gui`, `opts-game`, `opts-game-state`), and `scripts/crate_graph.py --check` passes. `CLAUDE.md` section 9 and `docs/src/contributing/standards.md` still name three crates only. The proposed text is under "Rule change for the owner to apply" in [decision 0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
