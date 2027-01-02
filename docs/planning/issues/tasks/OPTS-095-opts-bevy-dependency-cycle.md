---
id: OPTS-095
type: task
title: "The opts-bevy dependency cycle blocks Bevy routing for crate splits"
status: blocked
resolution: null
priority: high
severity: major
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-090, OPTS-092, OPTS-093]
commits: [de19c188]
labels: []
created: 2026-11-26
updated: 2027-01-02
---

# OPTS-095: The opts-bevy dependency cycle blocks Bevy routing for crate splits

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-095 (owner request, 2026-11-26: investigate the opts-bevy cycle, create issues, fix) |
| **Severity** | major (architecture; blocks the epics OPTS-090 and OPTS-092) |
| **Milestone** | none; owned by OPTS-093 (code audit, restructuring and monitoring) |
| **Status** | blocked: the owner has to apply the split rule to `docs/src/contributing/standards.md` and the epic method (decision 0098, OPTS-095 Q2) |

## Problem

The owner decided that a new crate that needs Bevy imports Bevy through `opts-bevy` (no new
exemption in the Bevy rule, OPTS-063). That only works for a crate that `opts-bevy` does not depend
on, directly or through other crates. Cargo rejects a cycle, so a Bevy part that depends on
`opts-bevy` cannot be a dependency of anything `opts-bevy` reaches.

Measured on integration (`crates/*/Cargo.toml`, a read-only check): `opts-bevy` reaches these
epic crates: `opts-audio`, `opts-light-quality`, `opts-omsi-text`, `opts-sim-passengers`,
`opts-spatial-zones`, `opts-traffic`. It does not reach `opts-game-state` or `opts-challenge`.

## Findings per epic

- **opts-light-quality (OPTS-090):** the Bevy-free `levels` module moved to
  `opts-light-quality-core`. The rest derives Bevy's `Resource` on `LightQuality`, which the
  modules that build it need, so it stays in the facade. Resolved for the split; the rest is a
  redesign, not a split.
- **opts-audio (OPTS-088):** the pure gain curves moved to `opts-audio-curves`. The sound engine
  stays in the facade (Bevy). No cycle, because it does not route through `opts-bevy`.
- **opts-spatial-zones (OPTS-092):** uses Bevy directly (13 files). `opts-bevy` depends on it.
  A Bevy split part that depends on `opts-bevy` would close the loop. Only a Bevy-free part can
  move out, as in OPTS-090.
- **opts-game-state (OPTS-084):** uses Bevy directly, but `opts-bevy` does not reach it, so its
  Bevy parts may depend on `opts-bevy`. No cycle.
- **opts-traffic (OPTS-085), opts-sim-passengers (OPTS-086), opts-omsi-text (OPTS-087):** no direct
  Bevy dependency. Their planned parts are pure. No cycle expected.
- **opts-shell-keys (OPTS-091), opts-challenge (OPTS-089):** no Bevy; split done.

## Rule to apply to every remaining split

Before a split, check the graph: if the crate being split is reached by `opts-bevy`, a part that
needs Bevy stays in the facade or in `opts-bevy`; only the Bevy-free part moves out, and the
moved part must not depend on `opts-bevy`.

## Done when

- The spatial-zones split is done (its Bevy-free part) or recorded as not possible with the reason.
- OPTS-090 and OPTS-092 say which part moved and which stays, with the cycle check result.
- The rule above is in the epic method for every remaining epic.

## Research (2026-12-24)

[Research note](../../../dev/research/iss095-2026-12-24.md). The spatial-zones cycle no longer exists: `opts-spatial-zones` reaches Bevy through `opts-bevy-core` (OPTS-127), not `opts-bevy`. The note suggests closing OPTS-095 as superseded, after a cargo-resolved check.

## Decision brief (2026-12-31)

### Q1. Close OPTS-095 as superseded?

The research says the spatial-zones cycle no longer exists: `opts-spatial-zones` reaches Bevy through `opts-bevy-core` (OPTS-127), not through `opts-bevy` (`docs/dev/research/iss095-2026-12-24.md`). The crate graph confirms the facade: `docs/src/architecture/crate-graph.md:119` names `opts-bevy-core` as the "Lower Bevy facade (OPTS-127, option a)" (verified).

Options:
- (a) Close as superseded, after a cargo-resolved check of the graph. Benefit: the ticket matches the code. Cost: one check (cargo metadata, no build). Risk: low.
- (b) Keep it open as the rule record. Benefit: the rule stays visible. Cost: an open ticket with no work. Risk: low.

Recommendation: (a), and move the rule (Q2) into the standards.

Owner provides: the yes to (a). The cargo-resolved check needs to run under the build lock.

### Q2. Put the split rule into the standards.

The rule to apply to every remaining split (ticket lines 58-60) is only in this ticket. Options: (a) add it to the epic method and to `docs/src/contributing/standards.md` (benefit: future splits see it; cost: a rule change, which CLAUDE.md §11 says the owner approves); (b) keep it in the ticket only. Recommendation: (a). Owner provides: the approval, since it changes the rules.

If the owner defers: the rule applies to epics OPTS-090 and OPTS-092 only, from this ticket.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Close as superseded once a resolved check of the graph shows no cycle and the rule of Q2 is written; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: The split rule goes into the epic method and the standards. The owner applies the text; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).

## Blocked (2027-01-02)

2027-01-02 swarm b04: blocked, the owner has to apply the split rule to `docs/src/contributing/standards.md` and the epic method (decision 0098, OPTS-095 Q2)

- Resolved graph check (2027-01-02, `cargo tree --offline -p opts-spatial-zones`): `opts-spatial-zones` depends on `opts-bevy-core` and not on `opts-bevy`; `opts-bevy` depends on `opts-spatial-zones`. No cycle. This meets the first condition of decision 0098 (Q1).
- The second condition, the rule written into the standards, changes a rule text that the owner applies. The ticket closes as superseded after that.
