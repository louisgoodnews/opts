# ADR-0016: One Shared Base for OMSI File Reading

| Metadata | Value |
| :--- | :--- |
| **ADR ID** | 0016 |
| **Status** | ✅ Accepted 2026-11-27 (owner decision in [OPTS-109](../../planning/issues/epics/OPTS-109-epic-omsi-reader-foundation.md)); recorded 2026-11-29 |
| **Date** | 2026-11-29 |
| **Deciders** | Project owner (OPTS-109 decision, 2026-11-27) |
| **Supersedes** | None |
| **Superseded by** | None |

---

## 📌 Context

Every OMSI file reader needs the same three things, and before OPTS-109 they were spread over several crates or missing:

1. **File lookup existed twice.** `OmsiInstall::find_file` in `opts-bevy` and `find_file` in `opts-catalogue` each resolved an install-relative path (backslashes, case, the install root). Their rules were not shared, so they could drift.
2. **Only the text side had a shared reader.** `opts-omsi-scan` decodes text, splits keyword blocks and parses values. Binary readers (`opts-omsi-binary`, the `.o3d` and `.x` readers) each bounds-checked their own bytes.
3. **Texture decoding sat in `opts-bevy`**, so a file-format concern depended on Bevy. That is the layering problem of OPTS-095.

The OMSI install references files with `..` path segments in many places, so lookup has to decide what a `..` that climbs above the install root means. That rule has to be fixed before the shared lookup exists, or each reader keeps its own answer.

If nothing is decided, the duplicated lookup keeps drifting, and each new file-type crate copies its own bounds checks.

## 🎯 Decision

**We will put OMSI file reading on one shared base, `opts-omsi-reader`, with two branches above it: `opts-omsi-scan` for text and `opts-omsi-binary` for binary. Every file-type crate depends on the base and on one branch, except `opts-omsi-binary`, which depends only on `opts-omsi-text` (decision [0052](../../decisions/0052-issue-status-and-adr-0016-corrections.md)).**

```
opts-omsi-reader          install-relative lookup and reading (base; no Bevy, no format knowledge)
   └── opts-omsi-scan     text branch: decoding, keyword blocks, value parsing
opts-omsi-binary          binary branch: bounds-checked byte cursor (opts_omsi_binary::cursor);
                          depends on opts-omsi-text, NOT on the base (decision 0052)
file-type crates          depend on the base and on one branch (the binary branch is the exception above)
```

The base owns:

- install-relative path resolution (backslash and slash equivalent, case-insensitive, relative to the install root);
- reading a resolved file into bytes, with one error type (`ReadError`);
- nothing else: no decoding, no format knowledge, no Bevy dependency.

**A `..` that climbs above the install root is rejected, not clamped.** `find_file` and the catalogue lookups return not-found. `read_resolved` returns `ReadError::Escape`. Each rejection logs a `warn` on the `opts_omsi_reader::escape` target, with the reference as written and the directory it was resolved from.

The text branch keeps its name, `opts-omsi-scan`. The binary branch keeps its name, `opts-omsi-binary`, and gains the cursor module.

Current state, as of stage 3: `opts-omsi-scan` depends on `opts-omsi-reader`. `opts-omsi-binary` does **not** depend on the base, because its readers parse byte slices that the caller supplies and do no file I/O. The OPTS-109 wording "`opts-omsi-binary` depends on `opts-omsi-reader`" is therefore not met, and the owner should confirm whether to keep it that way. This ADR records the crate graph as it is.

### Evidence for rejecting `..` escapes

A scan of the install found 66 references with a `..` segment that climb above the install root, in 20 files.

| Outcome if the `..` is clamped to the root | Count of 66 |
| :--- | ---: |
| Lands on a real file inside the install (wrong file) | 45 |
| Lands on an existing file outside the install | 0 |

Clamping would therefore resolve 45 of the 66 references to a file the author did not mean. Rejecting them returns not-found, which is the honest answer, and the warning shows where the bad reference is. No reference in the scan lands on an existing file outside the install, so rejection removes no valid lookup.

## 🧠 Rationale

| Reason | Explanation |
| :--- | :--- |
| **One lookup rule** | `find_file` exists in one place. The two former copies in `opts-bevy` and `opts-catalogue` delegate to it, so their public paths do not change. |
| **No Bevy in file reading** | The base has no Bevy dependency, so the binary and text readers can be tested and used without the engine. This is the layering fix OPTS-095 asked for. |
| **Safe `..` handling** | Rejection gives not-found for 66 references instead of 45 wrong files. The warning makes the bad references visible. |
| **Behaviour unchanged** | Each stage moved code without changing what any parser returns. The existing text and binary tests pass unchanged. |
| **Name churn avoided** | Keeping `opts-omsi-scan` and `opts-omsi-binary` means the consumers change only their dependency lines, and the file-type split can come later. |

## ⚖️ Alternatives Considered

| Alternative | Reason for Rejection |
| :--- | :--- |
| **Extend `opts-omsi-scan` into the base** | The scanner is text-specific: it decodes UTF-16 and CP1252 and splits keyword blocks. A binary reader would then depend on the text decoder, and the base would carry format knowledge. |
| **Rename the text crate to `opts-omsi-text-scan`** | The name would be more explicit, but the rename touches three consumers and the timetable, weather and text facades for no change in behaviour. It can be revisited when the file-type split happens. |
| **Put the base inside the `opts-omsi` facade** | `opts-omsi` depends on `opts-omsi-binary`. A base inside the facade would make `opts-omsi-binary` depend on `opts-omsi`, which is a cycle. |
| **Keep the two `find_file` copies** | The rules drift, and each new reader would need its own copy. |
| **Clamp `..` at the install root** | 45 of 66 references resolve to the wrong file inside the install. |
| **One base that also decodes text and binary** | Mixes format knowledge into the base, so it could no longer be shared by every reader without pulling in decoding. |

## 🌊 Consequences

### ✅ Positive
- File lookup has one implementation and one escape rule, with tests in `crates/opts-omsi-reader/tests/`.
- The text reader and the binary cursor each report bounds or decoding failures as typed errors, and the binary cursor's failures are `CursorError` values.
- The base has no Bevy and no format knowledge, so new file-type crates can depend on it without new layering exceptions.

### ⚠️ Negative
- Paths that used to clamp to the install root now return not-found. Any OMSI asset that relied on a clamped `..` will stop resolving (the 45 cases above). The warning exists so these can be found.
- `opts-omsi-binary` still depends on `opts-omsi-text`, through the `formats::text` re-export in `crates/opts-omsi-binary/src/formats/mod.rs`. The binary branch is therefore not independent of the text crate, which this ADR does not fix.
- The `.o3d` readers are not on the cursor yet, because their error types differ (`Truncated`, `VertexFormatMismatch`) and moving them would change behaviour.

### 🔄 Neutral
- `opts-omsi-binary` does not depend on the base. Whether it should is an owner decision, not a layering rule; it reads no files.
- Chunk walking is not in the cursor. The `.o3d` format has no chunk length field (see `docs/src/formats/binary/o3d-chunks.md`), so a generic walker cannot be specified yet.
- Texture decoding (`.dds`, `.bmp`, `.tga`) still sits in `opts-bevy` until its own issue moves it.

---

## 🔗 References

- [OPTS-109: Epic: an OMSI reader foundation](../../planning/issues/epics/OPTS-109-epic-omsi-reader-foundation.md)
- [ADR-0003: Layered, Highly Modular Crate Architecture](./0003-layered-crate-architecture.md)
- [ADR-0005: Workspace Crate Architecture](./0005-crate-architecture.md)
- [ADR-0014: Separate Legacy OMSI Data from the Native Model](./0014-data-model-separation.md)
- [Crate architecture and dependency graph](../architecture/crate-graph.md)
- [OPTS Glossary](../glossary.md)

---

## 📝 Notes

- **2026-11-27:** Owner decision recorded in OPTS-109 (base, two branches, `..` rejected).
- **2026-11-29:** Stage 4 of OPTS-109. The ADR records the graph as built through stage 3, including the `opts-omsi-binary` gap noted above.
