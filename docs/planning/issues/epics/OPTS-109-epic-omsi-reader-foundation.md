---
id: OPTS-109
type: epic
title: "Epic: an OMSI reader foundation (file lookup and reading, text and binary branches)"
status: blocked
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [c7a669a0]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-109: Epic: an OMSI reader foundation (file lookup and reading, text and binary branches)

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-109 (owner decision, 2026-11-27) |
| **Severity** | minor (structure; no player-visible change) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | blocked: two *Done when* items are not met as written (file lookup is not delegated to `opts-omsi-reader`; `.o3d` does not use the cursor), and the workspace test run is not done here |

## Problem

Three things that every OMSI file reader needs are spread over several crates or missing:

1. **File lookup is implemented twice.** `OmsiInstall::find_file` in `crates/opts-bevy/src/install/index.rs`
   and `find_file` in `crates/opts-catalogue/src/lookup.rs` both resolve an install-relative path
   (backslashes, case, the install root). The rules are not shared, so they can drift.
2. **The text reader is the only shared reader.** `opts-omsi-scan` decodes text (the UTF-16 byte-order
   mark, then CP1252 and UTF-8), splits keyword blocks, and parses values. Its consumers are
   `opts-omsi-text`, `opts-omsi-timetable` and `opts-omsi-weather`. There is no equivalent for binary
   files: `opts-omsi-binary` (the `.o3d` and `.x` readers) has no shared cursor, and each reader
   bounds-checks its own bytes.
3. **Texture decoding sits in `opts-bevy`** (`crates/opts-bevy/src/model/texture_load.rs` and the
   material code), so a file-format concern depends on Bevy. That is the layering problem of OPTS-095,
   and it is the reason the binary side needs a Bevy-free base.

## Decision

Build a file-reading foundation with one shared base and two branches above it. Every file-type crate
then depends on the base and on one branch, and none depends on `opts-bevy` to read a file.

```
opts-omsi-reader          file lookup and reading (base; no Bevy, no format knowledge)
   ├── opts-omsi-scan     text branch: decoding, keyword blocks, value parsing (existing crate, no rename)
   └── opts-omsi-binary   binary branch: bounds-checked cursor, little-endian primitives, UTF-16 strings,
                          chunk walking (existing crate, new primitives module)
file-type crates          depend on the base and on one branch (for example `.o3d` on the binary branch)
```

The text branch keeps the name `opts-omsi-scan`, so its three consumers change only by the dependency
line. (Alternative, rejected for now: rename it to `opts-omsi-text-scan`. The rename adds churn with no
gain while the file-type split is still ahead.)

The base is new: `opts-omsi-reader`. It owns:
- install-relative path resolution (backslash and slash, case-insensitive, relative to the install root);
- reading a resolved file into bytes, with one error type;
- nothing else. No decoding, no format knowledge, no Bevy.

## Stages

Each stage builds, tests and passes the structure gate on its own. Builds run through `cargo-seq.sh`.

1. **Done** (`feat(opts-omsi-reader, OPTS-109): file lookup and reading base crate`). **Base crate.** Create `opts-omsi-reader` with the lookup and read functions and their error type.
   Move `find_file` out of `opts-bevy` and `opts-catalogue`; both keep a thin wrapper that delegates to the
   base, so their public paths do not change. Test: case-insensitive lookup, backslash and slash
   equivalence, missing file, and the install-root boundary (no escape above the root).
   **Superseded (decision, owner):** the stage 1 boundary clamped a `..` at the install root. A `..`
   that climbs above the root is now **rejected**, not clamped: `find_file` and the catalogue lookups
   return not-found, `read_resolved` returns `ReadError::Escape`, and each rejection logs a `warn` on
   the `opts_omsi_reader::escape` target (reference as written, directory it was resolved from).
   Evidence: 66 escaping references in 20 files in the install; 45 of them would land on a real file
   inside the install if clamped; 0 land on an existing file outside the install. Clamping was
   therefore rejected: it resolves to the wrong file in 45 of 66 cases. Tests: `crates/opts-omsi-reader/tests/escape.rs`.
2. **Done** (`refactor(opts-omsi-scan, OPTS-109): read files through the reader base (stage 2)`, commit `8b5d7367`). **Text branch.** Make `opts-omsi-scan` depend on the base for reading. Its decode, block and value
   functions stay where they are. Test: the existing `opts-omsi-scan` tests still pass unchanged. Finding: `opts-omsi-scan` read no files before this stage (its lib doc said zero file I/O); the consumers read with `std::fs` themselves and are unchanged. The stage adds `read_text_resolved(root, rel)` (lookup and escape rules from the base, then `decode_bytes`); tests in `crates/opts-omsi-scan/tests/read.rs`.
3. **Done** (`feat(opts-omsi-binary, OPTS-109): bounds-checked byte cursor (stage 3)`, commit `87601e5d`; `refactor(opts-omsi-binary, OPTS-109): read the .x binary tokenizer through the cursor`, commit `0d377e91`). **Binary branch.** Add a cursor module to `opts-omsi-binary` (bounds-checked reads of little-endian
   integers and floats, length-prefixed strings, UTF-16 strings, chunk walking). Move the `.o3d` and `.x`
   readers onto it one at a time. Test: the existing binary tests pass unchanged; each cursor primitive
   has a test of its bounds failure. The stage adds `opts_omsi_binary::cursor` (`Cursor`, `LenWidth`, `CursorError`); tests in `crates/opts-omsi-binary/tests/cursor.rs` and `cursor_strings.rs`. Readers moved: the `.x` binary tokenizer (`formats/x/binary.rs`), a pure refactor with its error offsets unchanged; the existing tests pass unchanged. Not moved: the `.o3d` readers, because their errors are different types (`Truncated`, `VertexFormatMismatch`), so a move would change behaviour. Not done: chunk walking. The `.o3d` format has no chunk length field (`docs/src/formats/binary/o3d-chunks.md`), so a generic chunk walker cannot be specified from the spec.
4. **Done** (`docs(adr, OPTS-109): record the OMSI reader foundation decision`, the commit that adds ADR-0016; hash in the git log). **Documentation.** Update `docs/src/architecture/crate-graph.md` for the new edges and the base crate.
   Record the decision in ADR-0016 (`docs/src/adr/0016-omsi-reader-foundation.md`).

Texture file-type crates (`.dds`, `.bmp`, `.tga`) are not in this epic. They follow once stage 3 exists;
their own issue will be written then, and it moves the decoding out of `opts-bevy` (OPTS-095 routing).

## Out of scope

- Per-file-type crates for the rest of the formats. Owner decision: one crate per file type is wanted,
  but the split is a later epic, after the foundation exists. Spec-only types (OPTS-104) do not get a
  crate until they have a reader.
- Changes to what any format parser reads or returns. Behaviour is unchanged in every stage.

## Done when

- File lookup exists in one place: `opts-omsi-reader`. Both `find_file` implementations delegate to it.
- `opts-omsi-scan` depends on `opts-omsi-reader`; `opts-omsi-binary` reads no files and does not
  (ADR-0016, decision 0098); `opts-omsi-reader` depends on neither, and has no Bevy dependency.
- The cursor primitives exist in `opts-omsi-binary`, and `.o3d` and `.x` use them (generic chunk
  walking is out of scope, decision 0098).
- `cargo test --workspace --no-fail-fast` passes with the stage-specific tests added.
- `python3 scripts/structure_audit.py check` exits 0.
- `docs/src/architecture/crate-graph.md` shows the new edges.

## Decision brief (2026-12-31)

**Number of open questions: 3.**

### Q1. Must `opts-omsi-binary` depend on `opts-omsi-reader` (open *Done when* item)?

The ADR `docs/src/adr/0016-omsi-reader-foundation.md` says it does not, and gives the reason: the binary readers parse byte slices the caller supplies and do no file I/O. Its line 28 says the binary branch depends only on `opts-omsi-text` (decision 0052). The ticket's *Done when* requires the edge.

- **A. Accept the graph as built and amend the ticket's *Done when*.** Benefit: no unused dependency; matches the code's purpose. Cost: one line edited in the ticket. Risk: a future reader needing file lookup in binary code has to route it through the caller.
- **B. Add the edge now.** Benefit: matches the ticket. Cost: a dependency with no use. Risk: the base and the binary branch become coupled with no gain.

**Recommendation: A.** The ADR already asks the owner to confirm this.

### Q2. Chunk walking: in scope or dropped?

The ticket's stage 3 says chunk walking was not done, because the `.o3d` format has no chunk length field (`docs/src/formats/binary/o3d-chunks.md`, per the ticket). **Recommendation: drop it from this epic's scope** and record it as out of scope, since a generic walker cannot be specified from the spec. **If the owner defers:** the *Done when* list stays unmet on this item.

### Q3. Texture decoding (`.dds`, `.bmp`, `.tga`) and the milestone

Out of scope for this epic per the ticket (follow-up issue when stage 3 exists). The milestone is unassigned. **Recommendation:** open the follow-up issue now so the decoding move (OPTS-095 routing) is tracked; the owner assigns the milestone.

**Evidence.** ADR lines 19, 28 and 48 (read). The `opts-omsi-text` crate and decision 0052 file were not opened here (unverified).

**Owner needs:** confirm Q1 (A) and Q2 (drop); assign the milestone (Q3).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Accept the graph as built and amend the Done-when; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q2.** Decision 2027-01-02: Generic chunk walking is out of scope; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
- **Q3.** Decision 2027-01-02: Open a ticket for texture decoding now; the owner assigns its milestone; see [0098](../../../decisions/0098-owner-decisions-2027-01-02-crates-gates-and-process.md).
  Follow-up: a new ticket is needed.

## Swarm b05 (2027-01-02)

2027-01-02 swarm b05: blocked, the *Done when* list cannot be met from here. Checked against the tree:
- Not met: "Both `find_file` implementations delegate to it". `d687a76b` (M-0177) removed the dependency from `opts-bevy`, and the path rules moved to `opts-types` (`1f5bf4f0`, M-0180). `opts-bevy` and `opts-catalogue` have their own `find_file`. The owner or a new decision has to amend this item or ask for the delegation back.
- Met as amended (decision 0098 Q1): `opts-omsi-scan` depends on the base; `opts-omsi-binary` reads no files and does not. The base has no Bevy dependency.
- Not met: the `.o3d` readers still use `std::io::Cursor`, not `opts_omsi_binary::cursor` (`.x` does). Chunk walking is out of scope (decision 0098 Q2).
- Not run: `cargo test --workspace` (no full gate, owner decision 2026-12-27).
- `python3 scripts/structure_audit.py check` exits 0. The crate graph shows the edges.

The texture decoding follow-up (Q3) is [OPTS-360](../tasks/OPTS-360-texture-reader-crates.md).
