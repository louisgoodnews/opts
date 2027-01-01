# 0075: Allocation counts in benches and tests use the `stats_alloc` crate; OPTS adds no `unsafe`

| Field | Value |
| :--- | :--- |
| **Status** | accepted |
| **Date** | 2026-12-27 |
| **Decided by** | decision agent (owner delegation, 2026-12-27), on the OPTS-240 options |
| **Scope** | OPTS-240, OPTS-241, OPTS-162 (allocation counts); the OPTS-182 owner exception (`docs/src/contributing/standards.md` §2.10) and its reference, corrected here |

## Context

Allocation counts (OPTS-162, OPTS-241) need a counting global allocator. Writing one
needs `unsafe` (the `GlobalAlloc` impl). The workspace denies `unsafe_code`
(`Cargo.toml`). The §2.10 owner exception (OPTS-182) covers two production crates
only (`opts-omsi-view`, `opts-simd-math`) and states that test and bench code is
not covered. OPTS-182 cited "ADR 0071" as the record of that exception. ADR 0071 is
the replay format, so no record of the exception exists. Next free number in
`docs/decisions/` was 0075.

## Options

- **(a) `stats_alloc` as a dev-dependency.** The third-party crate contains the
  `unsafe` impl. No `unsafe` is written in any OPTS crate, so the lint, §2.10 and the
  `#[allow(unsafe_code)]` precedent are unchanged.
- **(b) A test-scoped `#[allow(unsafe_code)]` allocator in OPTS.** Needs a new
  exception sentence in §2.10 and an exception record.

## Decision

Option (a). Allocation counts in benches and tests use `stats_alloc` as a
dev-dependency. OPTS does not gain an `unsafe` block for this purpose.

This record also gives the missing record of the OPTS-182 owner exception (decided
2026-12-11, wording confirmed 2026-12-12). `unsafe` is allowed in one reviewed crate
per milestone: `opts-omsi-view` (M-0197, memory mapping) and `opts-simd-math`
(M-0200, SIMD). Test and bench code is not covered by that exception. The policy
text is in `docs/src/contributing/standards.md` §2.10; this record points there and
does not restate it.

## Reason

- No new unsafe surface is written by this project, and the workspace lint stays as
  it is. The owner's rule (OPTS-182) was written for production crates that need
  unsafe for performance; a counter does not need it.
- The `fuzz_parsers.rs` precedent stays as it is and is not widened.
- It takes one commit to adopt and one to undo (remove the dev-dependency).

## Consequences

- Adding `stats_alloc` is a change to `Cargo.toml` and `Cargo.lock`. Before the
  merge that adds it, its licence and supply chain are checked (the desk note
  fetched metadata for version 0.1.10 on 2026-12-23; the licence text and the
  advisory check were not read). This is open work for the change that adds it.
- The third-party crate's `unsafe` is outside the OPTS lint and is not reviewed
  under §2.10. The decision accepts that for a dev-only tool.
- OPTS-182 now points to this record for the exception, and to §2.10 for the policy
  text. ADR 0071 is no longer cited for it.
- OPTS-240, OPTS-241 and OPTS-162 can proceed once `stats_alloc` is added in a gated change.
- If the owner later rejects third-party `unsafe` even in dev-only code, this record
  is superseded by an option (b) record.

## Alternatives considered

- (b) Rejected for now: it adds a test-scoped exception to §2.10 without a need that
  `stats_alloc` leaves open.
