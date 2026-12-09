# Editor Architecture

| Metadata | Value |
| :--- | :--- |
| **Status** | 📝 Specification |
| **Layering** | Follows [ADR-0005](../adr/0005-crate-architecture.md): no upward dependencies, no cycles |

## 1. Crates

```mermaid
graph TD
    model["opts-model (L1)<br/>native content types · TOML and SQLite forms"]
    omsi["opts-omsi (L1)<br/>OMSI readers, import syntax layer (read only)"]
    imp["opts-importer (L1)<br/>OMSI to native import"]
    edit["opts-edit (L2, pure)<br/>documents · commands · undo · schema · validation · project"]
    sim["opts-sim (L2)<br/>script compiler · physics · pedestrians"]
    bevy["opts-bevy (L2)<br/>loaders · materials · scene spawning"]
    gui["opts-gui (L2)<br/>Material Design 3 widgets"]
    game["opts-game (L3 binary)<br/>AppState::Editor · viewport · panels · gizmos · sync"]
    tools["opts-tools (L3 binary)<br/>opts validate · pack · convert"]
    omsi --> imp
    model --> imp
    model --> edit
    imp --> edit
    sim --> edit
    edit --> game
    bevy --> game
    gui --> game
    edit --> tools
```

| Crate | New / changed | Responsibility | Must not |
| :--- | :--- | :--- | :--- |
| `opts-core` | facade, no code | Re-exports `opts-omsi` and `opts-l10n` at the old paths ([ADR-0060](../adr/0060-editor-implementation-decisions.md) §2). It gains no writers. | gain code |
| `opts-model` | changed (L1) | The native content types and their TOML form (`serde`; `toml_edit` for comment-preserving edits) and SQLite form. The native writers of content documents live here. | know OMSI or depend on `opts-omsi` |
| `opts-omsi` | unchanged in role | OMSI readers and the syntax layer that the import uses. Read only: it never writes an OMSI file ([ADR-0059](../adr/0059-native-formats-read-only-omsi.md)). | write OMSI files |
| `opts-importer` | changed (L1) | Turns OMSI reader output into `opts-model` values; the only crate that knows both. Imports `.hof` files into the SQLite database (slice S9). | write OMSI files |
| `opts-edit` | **new**, pure (L2) | Documents, the command bus with undo, the schema registry, the validation engine, the project model and the package builder. Deterministic and headless-testable. | depend on Bevy |
| `opts-sim` | unchanged in role | Script compilation (diagnostics while editing) and physics previews. | depend on the editor |
| `opts-bevy`, `opts-gui` | unchanged in role | The game's loaders and renderers (P3), and the widget library the editor panels use. | depend on the editor |
| `opts-game` | changed (L3) | `AppState::Editor`, the *Editor* menu entry, `--editor`, *Play from here*, and the editor's Bevy code: viewport tools, gizmos, panels and the sync between documents and the scene. Bevy is allowed here ([CLAUDE.md](../../../CLAUDE.md) §9). | hold format knowledge beyond what `opts-edit` and `opts-model` provide |
| `opts-tools` | changed (L3) | Headless commands on the same engine: `opts validate`, `opts pack`, `opts fmt` (canonical rewrite), `opts diff` (semantic diff of two projects). | |

No `opts-editor` crate is created ([ADR-0060](../adr/0060-editor-implementation-decisions.md) §1). Its Bevy code lives in `opts-game`.

`opts-sim` is used for script compilation (diagnostics while editing `.osc`) and physics previews; `opts-bevy` provides the exact loaders and renderers the game uses (P3).

## 2. Data flow

```mermaid
flowchart LR
    FS[(Overlay + OMSI install)] -->|read| DOC[Documents]
    DOC --> MODEL[Typed model]
    UI[Tools and panels] -->|EditorCommand| BUS[Command bus]
    BUS --> MODEL
    BUS --> UNDO[Undo stack + journal]
    MODEL -->|change events| SYNC[Scene sync]
    SYNC --> SCENE[Bevy scene]
    MODEL --> VAL[Incremental validation]
    VAL --> PANEL[Validation panel]
    MODEL -->|save| WR[Writers] -->|atomic write| FS
```

Rules:

* The **only** way to change content is an `EditorCommand` on the bus. Tools, property fields, scripts and the control protocol all submit commands.
* The typed model is the single source of truth while the editor runs. The Bevy scene is a *projection*: scene sync re-spawns only the entities of dirty elements (see §6).
* Files are written only by *Save*, *autosave to the journal* and *Export*; there is no write-through on each edit.

## 3. Documents, import and native formats

A **document** is one native file or one native table of a project. An OMSI file is never a document. The importer reads it once into native documents, and the import record keeps the source file, the keyword spelling found and the import warnings. The import record is read only.

Three layers:

1. **Import layer (read only).** `opts-omsi` reads OMSI text, with the syntax layer that keeps keyword blocks, verbatim runs and the detected encoding (CP1252, UTF-8, UTF-16 LE/BE with BOM; the `global.cfg` of *Oberstedt 2* is UTF-16, [`global-cfg.md`](../formats/map/global-cfg.md)). The layer serves reading and provenance only. Nothing is written back to the file.
2. **Typed layer.** `opts-model` holds the native types of each content kind, each with a schema version. Fields the specifications mark as open (❓) are kept as `Raw` and written back unchanged ([files and fidelity §6](files-and-fidelity.md#6-unknown-and-open-fields)). An edit changes the typed element; the element is the unit of change.
3. **Native files.** The typed layer is written by `opts-model` in two forms: TOML through `serde`, for authored content and manifests, and SQLite through `rusqlite`, for bulk data (timetables, routes and the `.hof` data). The native binary formats (meshes, heightfields, light maps, textures, sound) are ❓ open; a binary cache is added only where a measured load time needs it ([ADR-0059](../adr/0059-native-formats-read-only-omsi.md) §3).

**Canonical formatting.** Native TOML files are UTF-8 with LF line endings and a fixed order of tables and keys (the schema's order). Numbers are written in their shortest round-trip form. A native document that is opened and saved unchanged keeps its bytes: `toml_edit` keeps the document tree, so an edit rewrites the tables it changed and leaves the rest unchanged (rules R1 and R2 of [files and fidelity §5](files-and-fidelity.md#5-round-trip-guarantee-and-how-it-is-tested)). OMSI files are not round-tripped, because they are not written.

**Opening cost.** An imported OMSI tile is large (10–25 lines per object, tens of thousands of lines). The importer runs on a background thread. Documents are parsed lazily, per tile, and kept as `Arc` snapshots so the viewport and validation read without locks. Native tiles are read the same way.

## 4. Commands, undo, journal

```rust
trait EditorCommand: Send + Sync {
    fn label(&self) -> String;                       // "Move 3 objects"
    fn apply(&mut self, project: &mut Project) -> Result<Effects, EditError>;
    fn revert(&mut self, project: &mut Project) -> Result<Effects, EditError>;
    fn merge(&mut self, next: &dyn EditorCommand) -> bool; // drag steps collapse into one entry
    fn to_journal(&self) -> JournalEntry;            // serialisable for crash recovery
}
```

* **Transactions.** Compound edits (delete a spline = remove the spline block, clear `conn_id` links of its neighbours, delete attachments that name it, fix attachment indices of later splines) are one command with one undo step. A command is atomic: if any part fails, nothing changed.
* **Stable handles.** Elements are addressed by `(document, ElementId)`, where `ElementId` is the OMSI `id code` for objects and splines (unique per map, allocated from `[NextIDCode]` of `global.cfg`) and a generated stable id for elements without one (rules, paths, timetable rows). Indices — such as the spline index of `[splineAttachement]` or the lane index of a `[rule]` — are *derived* at write time, so inserting or deleting elements cannot silently re-target them.
* **Undo stack** per project, unlimited depth, bounded by memory; *Save* does not clear it.
* **Journal.** Every applied command is appended (fsync-batched) to `.opts-editor/journal.ndjson`; after a crash the project reopens at the last saved state and offers *Replay journal*.

## 5. Schema registry

For every format, `opts-edit::schema` declares keywords with parameter count, types, units, ranges, defaults, a one-line description and the specification page. Sources and uses:

| Source | Used for |
| :--- | :--- |
| the field tables of the format specifications (maintained next to the parser) | property panels (labels, units, sliders), the text editor's completion and hover help |
| the corpus statistics in the specifications | plausible ranges (a warning, not an error, outside them) |
| `❓` marks in the specifications | fields shown as *raw*, never normalised |

A test iterates every keyword listed in the specification tables and fails when the registry lacks it, so the specification and the editor cannot drift apart (P4).

## 6. Preview and synchronisation

* **Element-level rebuild.** Each scene entity carries `EditorElement(document, ElementId)`. A change event names the elements; scene sync despawns and re-spawns exactly those (an object: its meshes; a spline: its ribbon and the terrain carve of its neighbourhood; a tile's terrain: the tile mesh). The loaders are those of the game (`spawn_object`, `extrude_spline_segment`, …), refactored so they can build a single element; the same refactoring serves M-0046 (world loader extraction).
* **Gizmos and overlays** (selection outlines, spline control points, lane paths, traffic rules, terrain grid) are separate entities on an editor-only render layer, never part of the exported scene.
* **Hot reload bridge.** External changes to a project file (another editor, version control) arrive through the existing hot-reload pipeline ([ADR-0007](../adr/0007-hot-reload.md)); the document is reloaded if clean, otherwise a conflict banner offers *keep mine / take theirs / open diff*.
* **Play from here.** The editor writes the dirty documents to a *staging* overlay and starts a game session with `--project <dir> --map … --entry-at x,y,z`; the game's hot reload picks up later saves. A second window is used when the platform allows; otherwise the editor suspends its viewport.

## 7. Threading and performance budget

| Work | Where | Budget |
| :--- | :--- | :--- |
| Parse a tile, build the picking BVH | background pool | < 150 ms for a 3,000-object tile |
| Apply a command, emit change events | main thread | < 1 ms typical, < 8 ms for 1,000 elements |
| Scene sync of changed elements | main thread, amortised | ≤ 4 ms per frame, remainder next frame |
| Incremental validation | background | results within 250 ms of the last edit |
| Full validation of a project | background | progress bar, cancellable |
| Mesh decoding of scrambled content for display | existing decode pool | unchanged |

Picking uses a CPU BVH over element bounds (objects: transformed mesh bounds; splines: swept ribbon bounds; lanes: polyline capsules). The GPU is not read back.

## 8. Extension points

* **Tools** implement `EditorTool` (activate, pointer events, preview, commit as commands) and register in the tool palette.
* **Inspectors** are generated from the schema; special widgets (profile cross-section canvas, timetable grid, colour scheme chooser) register for a keyword or a content type.
* **Generators** (`opts-edit::generate`) create content from parameters: a junction from arm angles, a parking row, a bus stop with its objects and `Busstops.cfg` entry, an AI list from a depot description. The map generator research of M-0038 plugs in here.
* **Importers/exporters:** glTF/OBJ meshes → native meshes; heightmap images → terrain; CSV ⇄ timetables; OpenStreetMap extracts → spline layouts (later, optional).
* **Control protocol.** `editor.*` methods (open, select, run command, save, validate, screenshot) make every editor action scriptable and testable ([ADR-0006](../adr/0006-control-protocol.md)).

## 9. Testing strategy

| Level | Tests |
| :--- | :--- |
| Unit | each command: apply → revert restores the model; formatter golden tests; schema coverage test |
| Round trip | **native documents**: an unedited native TOML file keeps its bytes (R1); an edit changes only its element (R2); native binary files satisfy `parse(write(parse(bytes)))` = first parse (R3). **Import**: for every installed OMSI file the importer handles, the native copy loads the same data as the OMSI reader (R4). OMSI files are never written, so they are not round-tripped |
| Property | random command sequences with undo/redo keep the model valid and the validation clean |
| Integration | headless editor session on a fixture map: place objects, draw splines, save, reload in the game loader, compare the scene (counts, bounding boxes, screenshots) |
| Acceptance | the native content loads and renders in OPTS; a checklist of the imported OMSI originals is compared with the native copy in OPTS. OMSI 2 is not used as a test oracle for writes, because OPTS writes no OMSI files |
