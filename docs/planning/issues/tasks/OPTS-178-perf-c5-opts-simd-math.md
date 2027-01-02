---
id: OPTS-178
type: task
title: "C5: new crate `opts-simd-math` (L1) for batched IDM and ground probes"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0200
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-11
updated: 2027-01-02
---

# OPTS-178: C5: new crate `opts-simd-math` (L1) for batched IDM and ground probes

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0200](../../../src/roadmap/phase-20/M-0200.md) (phase 20) |
| **Status** | open: owner 2026-12-11: measure first; not started; desk research 2026-12-23, see Research below |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §6 C5 |

## Summary

Batched IDM and ground probes over 8 lanes with AVX2 or `std::simd`; scalar reference kept. Replaces scalar paths in `opts-car-following/src/lib.rs:142` and the probes in `opts-ground-height`. Estimate 2× to 4× (not measured).


## Owner decision (2026-12-11)

C5 decided 2026-12-11: measure first. Changed 2026-12-11: replaces the earlier "create it now". Start with a scalar version and a Criterion bench; create the crate only if the bench shows the gain (recommendation 7). Q3 still holds if it is created: it is the one reviewed `unsafe` crate, each reviewed before merge.
## Decision needed

- ADR 0069 (not yet written; proposed number).
- FMA and `unsafe` consequences (§8) answered; bit-equality test against the scalar path.

## Research (2026-12-23)

Desk research note: [iss162-178-sim-data-structures-2026-12-23](../../../dev/research/iss162-178-sim-data-structures-2026-12-23.md).

- Answered: `std::simd` is nightly-only per search snippets (not fetched; `doc.rust-lang.org` did not resolve); pinned toolchain is 1.97.1 (section 6.1).
- Stable alternative `wide` 1.8.0: Zlib OR Apache-2.0 OR MIT, Rust 1.90 (section 6.2). Autovectorisable SoA scalar code needs no crate and no `unsafe`.
- Determinism: `powf` in IDM (`lib.rs:149`) must stay per lane or use one shared formula to keep bits; FMA rule not confirmed from a fetched source (section 6.3, 6.4).
- Proposed: measure first. Bench proposed: `crates/opts-benchmark/benches/idm_batch.rs` with a bit test (section 6.5). Open: the owner decision on ADR 0069 and the `unsafe` scope.

## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. Nothing is decided.

**Premise check (verified).** The IDM function uses `powf` at `crates/opts-car-following/src/lib.rs:149` (verified). The ticket's bench `crates/opts-benchmark/benches/idm_batch.rs` does not exist (benches listed, verified). The pinned toolchain is 1.97.1 (state note §6.1, second-hand).

### Question 1. Build a SIMD crate, write scalar SoA code first, or wait?

- **(A) Scalar structure-of-arrays code first, measured** (recommended; the ticket's owner decision says "start with a scalar version"). Benefit: no crate, no `unsafe`; the compiler may vectorise it. Cost: a bench to write. Risk: no gain, which is the ticket's falsifier.
- **(B) The `wide` crate** (stable; the state note gives Zlib OR Apache-2.0 OR MIT and Rust 1.90). Benefit: explicit lanes on stable. Cost: a new dependency and its review. Risk: low.
- **(C) `std::simd`.** The state note says it is nightly-only (snippets only, not fetched). Not recommended on the pinned stable toolchain.

**Recommendation: (A) and create a crate only if the bench shows the gain.** **If the owner defers:** the scalar IDM stays as it is.

**Owner provides:** the bench run on an idle machine.

### Question 2. How much `unsafe` is allowed, and which ADR?

ADR 0069 is not written. The owner allowed `unsafe` in one reviewed crate per milestone (OPTS-182, M-0200). **Recommendation:** no `unsafe` unless (A) fails; if it does, the reviewed crate follows OPTS-182. **Owner provides:** confirmation.

### Question 3. Must the SIMD path match the scalar bits?

The ticket requires a bit-equality test against the scalar path. FMA changes the last bits, and the state note could not confirm the FMA rule from a fetched source. **Recommendation:** require bit equality, so no FMA in the SIMD path, and keep `powf` per lane. Changing that rule is a determinism-rule change (ADR 0070, delegated reviewer). **Owner provides:** confirmation that bit equality is required.

**Evidence gaps.** The `wide` licence and the `std::simd` status are second-hand.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Scalar structure-of-arrays code first, measured; a crate only if that shows a gain; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: No `unsafe` unless Q1 fails; then one reviewed crate under OPTS-182; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q3.** Decision 2027-01-02: The SIMD path must match the scalar bits, so no FMA; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
