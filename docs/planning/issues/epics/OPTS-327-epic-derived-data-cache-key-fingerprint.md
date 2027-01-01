---
id: OPTS-327
type: epic
title: "Epic: chain-cache key from a generator fingerprint instead of a constant (P1)"
status: blocked
resolution: null
priority: medium
severity: null
milestone: null
epic: null
blocked_by: [OPTS-326]
relates_to: [OPTS-164, OPTS-168]
commits: []
labels: [research, performance, textures]
created: 2026-12-31
updated: 2026-12-31
---

# OPTS-327: Epic: chain-cache key from a generator fingerprint instead of a constant (P1)
## Description

The DXT mip chain cache keys on `GENERATOR_VERSION = 1` (`crates/opts-bevy/src/texture/bc_mips.rs:25`), which a code change does not bump, and the key omits the decoder and `texpresso` versions. Replace the constant with a fingerprint of the files that define the output and of the relevant `Cargo.lock` versions. Proposal P1 in [cross-runtime-proposals-2026-12-31.md](../../../dev/research/cross-runtime-proposals-2026-12-31.md).

## Planned child tasks (not yet filed)

- Failing test: a change to the mip filter without a bump must miss the cache.
- Fingerprint implementation limited to the output-defining files.
- Hit and miss counts over a Köln cold and warm load, before and after.

## Done when

- [ ] The failing test is recorded with its assertion text, and passes after the change (CLAUDE.md §4).
- [ ] A comment-only change keeps every key.
- [ ] Hit and miss counts are reported for Köln.
