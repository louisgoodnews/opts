---
id: OPTS-176
type: task
title: "C3: new crate `opts-derived` (L1) for the content-addressed store"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0198
epic: null
blocked_by: []
relates_to: []
commits: []
labels: [deferred]
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-176: C3: new crate `opts-derived` (L1) for the content-addressed store

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0198](../../../src/roadmap/phase-20/M-0198.md) (phase 20) |
| **Status** | deferred: until the N4 design is signed off (owner, 2026-12-11, `docs/src/roadmap/phase-20/M-0193.md`) |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §6 C3 |

## Summary

Generalises `chain_cache`; replaces ad hoc `ContentCache` maps without eviction (`opts-bevy/src/model/cache.rs:30-45`) and per-process caches in `opts-world-load`.


## Owner decision (2026-12-11)

C3 decided 2026-12-11: follows once the N4 design (OPTS-168) is signed off, then decide.
## Decision needed

- ADR 0067 (not yet written; proposed number).
- Cache size and clean-room rule written into the crate docs.

## Research (2026-12-24)

[Desk research note](../../../dev/research/iss176-2026-12-24.md): the model caches are unbounded maps with no eviction beyond hot reload. An L1 crate would need `sha2` and `directories` unless the file store stays in `opts-bevy`, and the N4 design is not yet signed off.

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. The ticket is deferred until the N4 design is signed off (OPTS-168). Nothing here is decided.

**Premise check (verified).** The chain cache lives in `crates/opts-bevy/src/texture/chain_cache/`, with a 4 GiB cap (OPTS-187 decided to keep it, per the state note). The model caches the ticket names (`opts-bevy/src/model/cache.rs:30-45`) were not re-read by me.

### Question 1. Build the crate now, or keep it deferred until N4 is signed off?

- **(A) Keep deferred** (recommended). Benefit: no crate before the design. Cost: none now. Risk: none.
- **(B) Create `opts-derived` (L1) now.** Cost: it would pull `sha2` and `directories` into an L1 crate (state note), and the design is not signed off. Risk: a crate shaped before its first product exists.

**Recommendation: (A), and keep the file store in `opts-bevy` until two products use it.** **If the owner defers:** no effect on the product.

**Owner provides:** the N4 sign-off (OPTS-168) first.

### Question 2. Cache size and clean-room rule

The ticket asks for a cache size and a clean-room rule in the crate docs. The size is already 4 GiB for the chain cache. For the clean-room rule, the question is whether a local cache of OMSI-derived products, kept outside the repository, is allowed under ADR-0002 (`docs/src/adr/0002-clean-room-policy.md`, exists). **Recommendation:** allow it if it is never committed and never shipped or shared; the repository rule stays. **Owner provides:** confirmation of that reading, and the cache size for the new store (4 GiB, the current value, is the proposal).

**Evidence gaps.** The unbounded model caches are second-hand from the 2026-12-24 note.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The crate stays deferred until two products use the store; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: 4 GiB. Derived data may stay in the user's cache; it is never committed, shipped or shared; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
