# 0063: Editor element IDs: UUIDs for new splines, stored next free ID

- **Status:** decided
- **Date:** 2026-12-09
- **Decided by:** owner (relayed by the coordinator)
- **Scope:** the native editor file format (M-0051, slice S1 onward); the native TOML writer in `opts-model`
- **Supersedes:** none
- **ADR:** none (a follow-up to the open questions of ADR-0059 and the strategy page, section 7, item 1)

## Context

The native TOML format must store element IDs. OMSI id codes are unsigned 64-bit integers, and the TOML 1.0 integer is signed 64-bit, so the writer in `opts-model` rejects values above `i64::MAX`. The measured OMSI maximum is 235,379,999, far below that limit. Nothing in OPTS mints IDs yet. Open question 1 asked whether native splines get persistent IDs, and how.

## Decision

1. **Integer IDs** (imported objects and imported splines, OMSI codes) are TOML integers in the range 1 to `i64::MAX`. Rust keeps `u64`, and the range is checked on read and write, returning an error and never panicking. The round-trip test of `u64::MAX` becomes a rejection test.
2. **New native splines** get a **UUID version 7** (RFC 9562, time-ordered) as their persistent ID. Imported splines keep their OMSI integer ID.
3. **One unique ID space.** OMSI integer IDs and native UUIDs are checked together by the *Duplicate IDs* rule.
4. **The next free ID is stored in the native manifest.** It is not derived as max+1 at load.

## Consequences

- Native files cannot be read by a tool that only accepts OMSI integer IDs for splines. That is intended.
- Two branches that create splines do not collide on merge, because UUIDs do not depend on a shared counter.
- The writer and its test in `agent/editor-sprint1` change: the range check becomes the rule, and a UUID v7 kind is added for splines once S5 starts. UUID v7 is time-ordered, so new IDs sort by creation time and do not depend on a shared counter.
- Attachments name their spline by its ID, which is the UUID for native splines.

## Open

- The UUID kind of an element that is not a spline (objects) is not decided here; objects keep integer IDs for now.
- The exact manifest field name is left to the manifest specification.
