---
id: OPTS-168
type: task
title: "N4: content-addressed store for every derived product"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0193
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-168: N4: content-addressed store for every derived product

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0193](../../../src/roadmap/phase-20/M-0193.md) (phase 20) |
| **Status** | open: adopted by the owner 2026-12-11; no design or code yet (M-0193 not started); desk research 2026-12-23, see Research below |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §5 N4; §6 C3 |

## Summary

Each derived product (merged instancing mesh, composed ground texture, glass premultiply, foliage flag, parsed native model) is stored under the SHA-256 of its inputs and generator version; shared across maps.


## Owner decision (2026-12-11)

N4 decided 2026-12-11: adopt, prototyped on the instancing meshes first (M-0189, M-0193). Changed 2026-12-11: replaces the earlier "research spike first". C3 (OPTS-176) follows once the N4 design is signed off.
## Falsification

- Warm at least 2× faster on two of three maps, or falsified.
- Invalidation when the generator changes is tested.

## Research (2026-12-23)

Full note: [iss163-175 file read and derived store](../../../dev/research/iss163-175-file-read-and-derived-store-2026-12-23.md).

- Answered: key composition (kind, generator version with dependency fingerprint, input hashes, options, platform), invalidation, writers, corruption, eviction (note §4.2 to §4.3). Proposed for sign-off.
- Public prior art with the read mode of each source (Bazel, Unreal DDC, Bevy processor): note §4.4. Most sources were search snippets only.
- Still open: which product is worth the store first (the cold-cost split is not measured; R36 H1 is open), and whether the two other maps show the same split.

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. Nothing is decided. This ticket depends on the same measurement as OPTS-164; the first product and the falsifier arms are the two open questions.

### Question 1. Which product goes into the store first?

Same question as OPTS-164, Question 1. Options: (A) instancing meshes (owner approval, M-0189); (B) parsed O3D records; (C) mask arrays. Evidence: merged meshes are placement-keyed and not shareable across maps (state note §2.4); merging is off by default (`crates/opts-game/src/settings_registry/static_merging.rs`, verified); the cold costs are unmeasured. **Recommendation: choose after the cold-cost trace,** not before. **If the owner defers:** no store is built.

**Owner provides:** the choice, after the trace (see OPTS-164 and OPTS-163 for the map set).

### Question 2. Is the falsifier defined with the chain cache on in both arms?

The falsifier is "warm at least 2× faster on two of three maps". The chain cache already exists (`crates/opts-bevy/src/texture/bc_mips.rs:124`, verified), so comparing store on and off without fixing the chain cache can pass or fail for the wrong reason. **Recommendation: define both arms with the chain cache on** (state note §2.6). **If the owner defers:** the falsifier stays ambiguous.

**Owner provides:** confirmation of the arms.

### Question 3. Which generator version goes into the key?

The ticket's invalidation rule ("invalidation when the generator changes is tested") needs a key that covers the decoder. The constant `GENERATOR_VERSION = 1` is hand-maintained and does not cover the dependency versions. **Recommendation: a dependency fingerprint from `Cargo.lock`** (OPTS-164, Question 3). **Owner provides:** confirmation that the cache may be invalidated on lockfile change.

**Evidence gaps.** The store's design (key, writers, eviction) is in the state note and the 2026-12-23 note, not re-read by me.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: As OPTS-164 Q1: the trace chooses; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: As OPTS-164 Q2: chain cache on in both arms; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q3.** Decision 2027-01-02: As OPTS-164 Q3: a `Cargo.lock` fingerprint; a lockfile change may empty the cache; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
