# ADR-0059: OPTS reads OMSI files and never writes them; OPTS' own files are modern and native

| Metadata | Value |
| :--- | :--- |
| **ADR ID** | 0059 |
| **Status** | ✅ Accepted 2026-12-09 (the owner accepted the recommended answers of the editor research and then decided the points below) |
| **Date** | 2026-12-09 |
| **Deciders** | Project lead |
| **Supersedes** | Parts of [ADR-0008](0008-editor-mode.md) (decision 3: overlays of OMSI files and the *Install into OMSI* action) and the OMSI-layout rules of [files-and-fidelity](../editor/files-and-fidelity.md) (§5, requirements R1 and R2) and [workflow-and-packaging](../editor/workflow-and-packaging.md) (§1 overlay layout, export in OMSI layout) |
| **Superseded by** | None |

---

## 📌 Context

The editor research of 2026-12-09 proposed an overlay that mirrors the OMSI layout and writes OMSI text byte for byte, so that the game reads the overlay unchanged. The owner rejected that: OPTS should understand OMSI files, but it must never create OMSI files. OPTS' own files are optimised for modern gaming.

The research also asked which format OPTS' own files should use, how to convert the OMSI configuration and content files, and how to handle the `.hof` files.

## ✅ Decision

1. **Read only.** OPTS reads OMSI files (the readers in `opts-omsi`, `opts-omsi-map` and the others) and imports them. It never writes an OMSI-format file, and it has no *Install into OMSI* action and no export in OMSI layout. OPTS keeps its own content directories, separate from the installation, where its files and its packages live.
2. **OPTS' own files are modern.** Their encoding is UTF-8 with LF line endings. Their structure is designed for the game, not copied from OMSI.
3. **Formats by purpose:**
   - Authored content and project manifests: **TOML**, read and written with `serde`. The project manifest is `project.opts.toml`.
   - Comment-preserving edits of TOML files: **`toml_edit`**, added as a dependency when the first writer needs it. Accepted by the owner.
   - Bulk, queryable data (routes, timetables, the `.hof` data below): **SQLite**, through the `rusqlite` dependency that the workspace already uses (`opts-catalogue`, `opts-settings-io`).
   - Runtime caches derived from the TOML and SQLite sources: binary, rebuilt when the source changes, never edited by hand. Only where a measured load time needs it.
4. **Why TOML and not the alternatives.**
   - *JSON*: no comments, and poor for hand-editing, which modders and authors do. Unknown-field preservation needs `preserve_order`, which the workspace does not enable.
   - *RON*: supports comments, but has little precedent in content files and is less familiar to modders. It stays where it is (theme files).
   - *Binary formats* (bincode, postcard, rkyv): fastest to load, but not editable and not diffable in Git. They are used only as the caches of point 3.
   - *SQLite for everything*: good for queries, poor for reviewing a change in Git. Content files stay TOML; SQLite holds only the bulk data.
5. **`.hof` files.** OPTS builds a new crate that reads all `.hof` files and produces a SQLite database with the routes and their stops and times. The database supports in-application editing and the editor, and a translation of the `.hof` structure that the ticket printers and bus boards read. The crate name and layer are decided with its first milestone.
6. **Overlays.** A project overlay holds OPTS-native files only. The game loads the native files of an overlay, and the installation is read as before. The overlay no longer mirrors the OMSI layout.
7. **Content the editor creates is OPTS' own.** Houses, streets, walkways, trees and the other procedural content of the builder (OPTS-145, M-0181), and any content a user authors, are native OPTS files in OPTS' content directories. They need not be OMSI-format files and need not be loadable by OMSI. The asset library and the generators use the same native formats.

## 🔁 Consequences

- Revise the editor specs against this ADR:
  - [ADR-0008](0008-editor-mode.md) decision 3, and the *Install into OMSI* action;
  - [files-and-fidelity](../editor/files-and-fidelity.md) §5, requirements R1 and R2 (byte-for-byte OMSI round trip). The lossless layer of the research is no longer needed as a writer;
  - [workflow-and-packaging](../editor/workflow-and-packaging.md) §1 (the overlay layout) and the export table row (OMSI-relative layout).
- The game must load the native files. Its loaders in `opts-world-load` and `opts-game` need a native path next to the OMSI one.
- The conversion of OMSI content (the research's order: `.zug`, `.org` and `.dsc`, then `.sli` and `.sco`, then the rest) becomes an import into the native formats. The `.osc` scripts stay hash-only in the installation. Script text is stored only in a user's own overlay, with the clean-room rule of CLAUDE.md §8.
- Unchanged: the non-destructive principle (P1 in the editor README), the SHA-256 manifest of the installation before and after an edit (S5), and the Syntax layer of the OMSI readers in `opts-omsi` (S2), which stays for reading.

## ❓ Open after this decision

- The name and layer of the `.hof` crate, and its first milestone (the owner accepted that `.hof` is not in the first milestone).
- The native file layout of the editor documents (one file per content type or per element).
- Whether a binary cache is needed at all, decided by measurement.
