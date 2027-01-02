---
id: OPTS-164
type: task
title: "Derived products are cached ad hoc; extend the DXT chain cache to all derived products"
status: blocked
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

# OPTS-164: Derived products are cached ad hoc; extend the DXT chain cache to all derived products

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0193](../../../src/roadmap/phase-20/M-0193.md) (phase 20) |
| **Status** | blocked: the cold-cost trace and the warm against cold runs on three maps need the game installation. |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |
| **Audit** | [perf-paradigms-2026-12-11](../../../dev/audits/perf-paradigms-2026-12-11.md) §1.1 item 10; §5 N4 |

## Summary

The DXT chain cache is SHA-256 keyed with atomic writes and a 4 GiB LRU (`crates/opts-bevy/src/texture/chain_cache.rs:1-20`, `docs/planning/BOARD.md:135`). Warm Köln load 0.2 s versus about 4 s cold (`BOARD.md:320`).

## Owner decision (2026-12-11)

R10 approved: go ahead with the content-addressed derived-data store, starting with the instancing meshes (M-0189).

## Acceptance

- Warm versus cold on three maps, store on and off; warm at least 2× faster on two of three maps (N4 falsifier).
- Generator version in every key.
- Clean-room: nothing OMSI-derived in the repository.

## Research (2026-12-23)

Full note: [iss163-175 file read and derived store](../../../dev/research/iss163-175-file-read-and-derived-store-2026-12-23.md).

- Current chain cache: 128-bit truncated SHA-256 key, versioned file name and header, FNV checksum, temp file and rename, mtime LRU prune once per process at 4 GiB (note §3). The key does not cover the decoder or `texpresso` version, which is the main gap.
- Candidate products checked (note §4.1): the audit's CPU ground composition is not used by the game (benchmark only); merged meshes are not shareable across maps because placement is in the key.
- Proposed key and invalidation rules (note §4.2 to §4.3). Owner sign-off needed.
- Proposed: measure first, on one product with a measured cold cost. The `BOARD.md` 4 GiB line is `BOARD.md:136`, not `:135`.

## Design (2026-12-31)

Report: [iss164-derived-store-design-2026-12-31](../../../dev/research/iss164-derived-store-design-2026-12-31.md).

- Decisions proposed: key composition and generator fingerprint, SHA-256 kept, one store module beside the chain cache, 4 GiB cap with periodic pruning, `OPTS_DERIVED_STORE=off` for measurement.
- Change of first product proposed: the merged instancing mesh is not shareable across maps (placement is baked in); the local part mesh is. Owner must confirm.
- Measurement not run: needs the owner's machine, installed maps and the build and game locks.
## Decision brief (2026-12-31)

Prepared by a desk-research agent from the ticket and linked notes. Nothing here is decided; the cold cost per product is not measured, so the first product cannot yet be chosen on evidence.

**Premise check (verified).** Only the DXT chain cache exists. The key uses `GENERATOR_VERSION: u32 = 1` (`crates/opts-bevy/src/texture/bc_mips.rs:25`, used at `:124`). It does not include the decoder or `texpresso` version, which is the main gap the ticket's "generator version in every key" acceptance targets. No other content-hash cache exists (state note §2.4, `ProjectDirs` grep).

### Question 1. Which product is the first one in the store?

- **(A) Instancing meshes (owner R10, M-0189), as approved.** Benefit: the owner's approved start. Cost: merged meshes are keyed by placement, so they are not shareable across maps (state note §2.4), and merging is off by default (`crates/opts-game/src/settings_registry/static_merging.rs`, verified). Risk: a store that helps only one map and only when the setting is on.
- **(B) Parsed O3D records.** Benefit: in memory only today (`ContentCache::parts`); a store could share them across maps. Cost: the key must cover the parser version. Risk: the cold cost is not measured, so the gain may be small.
- **(C) Mask arrays for ground material.** Benefit: a real per-tile cost on the main thread (`terrain.material`, see OPTS-161). Cost: the split of decode and resample is not measured. Risk: same as (B).

**Recommendation: do not choose yet.** Run the cold-cost trace first (shared with OPTS-163). If the owner must choose now, choose the product with the largest measured cold cost; the evidence already argues against (A) as the only first product, because its key depends on placement.

**If the owner defers:** no store is built; the chain cache keeps covering the Köln warm case (0.2 s against about 4 s cold, `docs/planning/BOARD.md:320`, verified).

**Owner provides:** the choice (R10 as is, or "first product chosen by the trace"), and the trace run.

### Question 2. What is the falsifier's baseline?

The ticket asks for "warm at least 2× faster on two of three maps, store on and off". The state note points out that the chain cache is already on in both arms if the comparison is made today, so the store's gain can come only from products the chain cache does not cover. Options: (A) chain cache on in both arms, store on versus off (recommended); (B) chain cache off in both arms, which mixes in the chain cache gain and makes 2× too easy.

**Recommendation: (A).** **If the owner defers:** the falsifier stays as written and may be passed or failed for the wrong reason.

**Owner provides:** confirmation of (A).

### Question 3. What goes into the key?

The ticket requires the generator version in every key. Options: (A) bump a hand-written constant (today's approach; easy to forget, as the gap shows); (B) a fingerprint of the decoder and `texpresso` versions from `Cargo.lock` (state note §4.2); (C) both. **Recommendation: (B).** Risk: any lockfile change invalidates every entry, which is acceptable for a cache.

**Owner provides:** confirmation that the cache can be invalidated on dependency updates.

**Clean-room note.** Local cache files are outside the repository (`ProjectDirs`). The ticket says "nothing OMSI-derived in the repository"; that holds if the cache is not committed. Owner confirms this reading under ADR-0002 (`docs/src/adr/0002-clean-room-policy.md`, exists).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The cold-cost trace chooses the first product; if costs are close, the part mesh comes before the merged mesh; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q2.** Decision 2027-01-02: Chain cache on in both arms; only the store is switched; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **Q3.** Decision 2027-01-02: The key uses a fingerprint of the decoder and `texpresso` versions from `Cargo.lock`; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).
- **D1 to D9.** Decision 2027-01-02: Accept D1 to D9 as the design. D7 stays an environment variable for the measurement. Nothing is built before the trace of Q1; see [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md).

## Swarm b08 (2027-01-02)

2027-01-02 swarm b08: blocked, the cold-cost trace and the warm against cold runs on three maps need the game installation. Checked on `origin/master`: no derived-data store exists; decision [0096](../../../decisions/0096-owner-decisions-2027-01-02-performance.md) says nothing is built before the trace chooses the first product.
