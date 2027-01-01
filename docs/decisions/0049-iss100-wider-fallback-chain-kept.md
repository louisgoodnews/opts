# 0049: The wider texture fallback chain stays as an OPTS superset; no narrowing until a runtime test shows what OMSI does

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-03 |
| **Decided by** | the coordinating session, on a read-only research report (agent `a8f9e258`) |
| **Scope** | `crates/opts-bevy/src/model/texture_load.rs` (`find_texture`), [OPTS-100](../planning/issues/tasks/OPTS-100-texture-fallback-chain.md), `docs/src/formats/textures.md` |

## Context

OPTS-100 asked whether OPTS should try more texture extensions (`tga`, `png`, `jpg`) and a name search anywhere in the install, or only what the spec records (`.bmp` to `.dds`, rule T204). The current code tries exact, then `dds`, `bmp`, `tga`, `png`, `jpg` per folder, then a same-named file anywhere in the install. The name search rescued about 4 % of scenery references in an earlier replay (1,262 of 29,845). Those counts are not re-run, and the OPTS-101 bump-map totals do not reconcile with the replay.

## Decision

1. The current chain is kept. It is recorded as an OPTS superset of the spec, in the spec and in the function's doc comment.
2. No step is removed now. Narrowing would break the loads the name search rescues.
3. Order of work: (a) document the superset; (b) run the runtime test with OPTS fixtures; (c) only if OMSI does not fall back to `tga`, `png` or `jpg`, narrow `find_texture` to `dds` and `bmp`.
4. Risks recorded: a same-named file from another pack can be picked up silently; every miss walks the whole install; the tests use only OPTS fixtures, so no OMSI assets are copied (clean-room policy, ADR-0002).

## Open

- Runtime behaviour of OMSI on alternates (not tested).
- The 42 `.bmp` misses with a `.dds` elsewhere need a per-request folder log.
- The OPTS-101 bump-map totals need reconciling.
