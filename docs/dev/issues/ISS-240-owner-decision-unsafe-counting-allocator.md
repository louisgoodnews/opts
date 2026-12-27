# ISS-240: owner decision: how allocation counts are taken in benches and tests

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | none |
| **Status** | open: owner decision. Blocks [ISS-241](ISS-241-perf-tile-scan-allocation-count.md) and the allocation counts in [ISS-162](ISS-162-perf-allocation-per-step.md) |
| **Area** | governance, unsafe policy |

## Question

Allocation counts need a counting global allocator. Writing one needs `unsafe` (the `GlobalAlloc` impl). [ISS-182](ISS-182-perf-q3-unsafe-policy.md) allows `unsafe` in one reviewed crate per named milestone (M-0197 memory mapping, M-0200 SIMD). A counting allocator in a bench is neither. The ISS-182 text cites "ADR 0071" for the exception. `docs/decisions/0071-replay-format.md` is a different decision, and no exception record was found (desk note `docs/dev/research/iss162-178-sim-data-structures-2026-12-23.md`, section 7).

Options, as the desk note gives them:

- (a) Use the `stats_alloc` crate (metadata fetched 2026-12-23, version 0.1.10). OPTS itself has no `unsafe`. Recommended by the desk note.
- (b) Owner allows `#[allow(unsafe_code)]` in test and bench allocators only, following the precedent in `crates/opts-omsi/tests/fuzz_parsers.rs:18`, and records this in a new ADR.

## Decision needed

Owner chooses (a) or (b). If (b), the owner also decides the ADR number and whether ISS-182 gets a correction for the missing ADR 0071 record.

## Clean-room note

No OMSI binary or asset is involved.
