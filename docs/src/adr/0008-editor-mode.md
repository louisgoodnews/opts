# ADR-0008: Editor mode inside the game executable, with overlay projects

* **Status:** Proposed (2026-10-11); decision 3 and parts of 4 and 5 are superseded by [ADR-0059](0059-native-formats-read-only-omsi.md) (2026-12-09): OPTS never writes OMSI files, and the editor writes OPTS' own content.
* **Context:** OPTS can play OMSI content. Users also need to repair, adapt and create content (maps, vehicles, timetables …). OMSI's own editor is closed; community tools are fragmented.
* **Decision:**
  1. The editor is an **application state** of `opts-game` (`AppState::Editor`, `--editor`) backed by two new crates: `opts-edit` (pure documents, commands, schema, validation, project) and `opts-editor` (Bevy tools and panels). The lossless text layer that reads OMSI files lives in `opts-omsi`, and `opts-core` stays a facade (the editor's accepted decision S2).
  2. The viewport is the **game renderer**; the editor adds overlays only.
  3. Projects are **overlays of OPTS-native files** over a read-only OMSI installation. The installation is never modified, and the editor never writes an OMSI-format file. Content lives in OPTS' own content directories; there is no *Install into OMSI* action. (ADR-0059.)
  4. OPTS-native files are **modern** (UTF-8, LF, TOML or SQLite) and round-trip **losslessly** through their own schema; unknown fields are preserved; the schema registry is generated from OPTS' native schema and the specifications it reads.
  5. **Protected (scrambled) meshes are read-only** and are never written or exported. OPTS' own meshes use the native mesh format.
  6. Everything the editor does is a **command**, scriptable through the control protocol (`editor.*`).
* **Consequences:** + one renderer, one set of loaders; + safe by construction; + testable headlessly; − the loaders must be refactored to rebuild single elements (M-0046); − there is no OMSI acceptance test for what the editor writes, because OPTS' files are not OMSI files; their correctness is checked by OPTS' own schema and tests; − larger workspace (two crates).
* **Alternatives considered:** a separate editor binary (duplicates the renderer and loaders); editing files in place (violates P1); a database-backed document store (loses file fidelity and Git-friendliness); web-based editor (cannot share the Bevy renderer).
* **Specification:** [Editor mode](../editor/README.md).
