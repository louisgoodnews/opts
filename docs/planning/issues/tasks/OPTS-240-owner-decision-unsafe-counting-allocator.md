---
id: OPTS-240
type: task
title: "owner decision: how allocation counts are taken in benches and tests"
status: backlog
resolution: null
priority: high
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-241, OPTS-162]
commits: []
labels: []
created: 2026-12-27
updated: 2026-12-27
---

# OPTS-240: owner decision: how allocation counts are taken in benches and tests

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | none |
| **Status** | decided 2026-12-27 by the agent: option (a), `stats_alloc` as a dev-dependency; OPTS adds no `unsafe`. Record [0075](../../../decisions/0075-counting-allocator-via-stats-alloc.md). Open: add the crate after its licence and supply-chain check; then [OPTS-241](OPTS-241-perf-tile-scan-allocation-count.md) and the counts in [OPTS-162](OPTS-162-perf-allocation-per-step.md) can run. |
| **Area** | governance, unsafe policy |

## Question

Allocation counts need a counting global allocator. Writing one needs `unsafe` (the `GlobalAlloc` impl). [OPTS-182](OPTS-182-perf-q3-unsafe-policy.md) allows `unsafe` in one reviewed crate per named milestone (M-0197 memory mapping, M-0200 SIMD). A counting allocator in a bench is neither. The OPTS-182 text cites "ADR 0071" for the exception. `docs/decisions/0071-replay-format.md` is a different decision, and no exception record was found (desk note `docs/dev/research/iss162-178-sim-data-structures-2026-12-23.md`, section 7).

Options, as the desk note gives them:

- (a) Use the `stats_alloc` crate (metadata fetched 2026-12-23, version 0.1.10). OPTS itself has no `unsafe`. Recommended by the desk note.
- (b) Owner allows `#[allow(unsafe_code)]` in test and bench allocators only, following the precedent in `crates/opts-omsi/tests/fuzz_parsers.rs:18`, and records this in a new ADR.

## Decision needed

Owner chooses (a) or (b). If (b), the owner also decides the ADR number and whether OPTS-182 gets a correction for the missing ADR 0071 record.

## Clean-room note

No OMSI binary or asset is involved.

## Decision (2026-12-27, by the agent)

Option (a). Reason: no `unsafe` is written in any OPTS crate, so the workspace lint and the OPTS-182 exception are not touched, and the test-scoped `allow` precedent stays as it is. Option (b) would add a new exception to §2.10 for a need that (a) meets.

Consequences: `Cargo.toml` dev-dependency and `Cargo.lock` change in one gated commit (licence and supply-chain check first). Third-party `unsafe` in the crate is outside the OPTS lint. Full record: [0075](../../../decisions/0075-counting-allocator-via-stats-alloc.md).

## Supply-chain check (2026-12-31)

Checked before the dependency was added (`stats_alloc` 0.1.10, the version in `Cargo.lock`).

- **Licence:** MIT (crates.io metadata and the manifest). `deny.toml` allows MIT. The `.crate` file
  ships no licence file, only the manifest, README, CHANGELOG and `src/lib.rs`.
- **Dependencies:** none (crates.io dependency list is empty). No build script, no procedural macro.
  Features `default` and `nightly`; the test uses the default.
- **Integrity:** SHA-256 of the downloaded `.crate` is `5c0e0442…25eec`, the checksum in `Cargo.lock`.
- **Repository and release:** `github.com/neoeinstein/stats_alloc`, one publisher. Latest and only
  recent release 0.1.10 on 2022-03-30; no release since (about 4.7 years at the check).
  About 23.5 million downloads.
- **Source (read once, `src/lib.rs`, 283 lines):** one counter struct over an inner `GlobalAlloc`
  (`System` here). Its `unsafe` is two `GlobalAlloc` impls (for `StatsAlloc<T>` and for
  `&StatsAlloc<T>`, the second forwarding to the first). Each method bumps `SeqCst` atomic counters,
  then calls the inner `alloc`, `alloc_zeroed`, `realloc` or `dealloc` with the same arguments. It
  does not keep pointers or write memory itself. `realloc` only does size arithmetic on the counters.
- **Scope:** a dev-dependency of `opts-bevy-instancing`, used by one integration test binary
  (`tests/bake_allocations.rs`). It is not in any shipped build. OPTS writes no `unsafe`.
- **Checks run:** `cargo deny check licenses bans sources` exit 0 (`bans ok, licenses ok, sources ok`).
  `cargo deny check advisories` was not run in this pass. `python3 scripts/crate_graph.py --check`:
  134 crates, 0 differences.

Verdict: nothing found that speaks against the crate. The points to know are that its last release is
from 2022 and that its `unsafe` is third-party, outside the OPTS lint, as decision 0075 already says.

## Decision brief (2026-12-31)

One open question, and it is a governance point.

### Q1. Ratify the delegated choice of `stats_alloc` (option a), or allow `unsafe` in test and bench allocators (option b)?
- **a. Ratify decision 0075 (recommended).** Benefit: OPTS writes no `unsafe`; the OPTS-182 exception is not touched. The crate has no dependencies and its licence is MIT (ticket lines 55-58). Cost: the crate's `unsafe` is third-party and outside the OPTS lint. Risk: the last release is from 2022-03-30 (ticket line 61).
- **b. Allow `#[allow(unsafe_code)]` in test allocators under a new ADR.** Benefit: first-party code that the project reviews. Cost: a new exception to the standards, section 2.10. Risk: more `unsafe` in the repository.
- **Evidence:** `docs/decisions/0075-counting-allocator-via-stats-alloc.md:5` ("decided by decision agent (owner delegation, 2026-12-27)"); `docs/planning/issues/tasks/OPTS-182-perf-q3-unsafe-policy.md:34` (owner decision on `unsafe`, 2026-12-11); ticket lines 51-75 (supply-chain check, 2026-12-31).
- **Note:** the ticket header calls this an "owner decision" but the record says the agent decided under delegation. The supply-chain check is already written, and the crate is in use by a test of `opts-bevy-instancing` (ticket line 68).
- **Recommendation:** a. A short "yes" from the owner closes the ticket.
- **If the owner defers:** the crate stays in use under 0075, which the owner has not confirmed.
- **Owner needs:** a yes or no to decision 0075. `CLAUDE.md` section 11 asks for owner input on changes to rules, and OPTS-182 governs `unsafe`.

## Agent brief

Proposal, not a decision: [owner briefs for OPTS-240, OPTS-323 and OPTS-331](../../../dev/research/opts-240-323-331-owner-briefs-2027-01-01.md) (2027-01-01).
