# Editor Implementation Strategy

| Metadata | Value |
| :--- | :--- |
| **Status** | 📝 Plan (2026-12-09). Decisions in [ADR-0060](../adr/0060-editor-implementation-decisions.md) and [ADR-0059](../adr/0059-native-formats-read-only-omsi.md) are binding; estimates are guesses. |
| **Milestone** | [M-0051](../roadmap/phase-6/M-0051.md) and the milestones it depends on |
| **Relates to** | [Editor roadmap](roadmap.md) (the acceptance criteria per deliverable), [architecture](architecture.md) |

## 1. Current state

* **Native model: a stub.** `crates/opts-model/src/lib.rs` describes itself as the native model and its TOML form. Only the vehicle module uses serde. The map types have no serialisation yet. The object ID (`id_code`, `u64`) is the basis of identity.
* **OMSI readers:** `opts-omsi`, `opts-omsi-map` and the per-format crates. `opts-importer` is the only crate that knows both the readers and `opts-model`.
* **Game loaders:** `opts-bevy/src/loader.rs` (over the 150-line limit) and `opts-game/src/in_game/omsi_world/` (the scope of M-0046). Reusable spawn helpers exist for scenery extrusion and terrain meshes.
* **Control protocol:** no `editor.*` method exists yet. [ADR-0006](../adr/0006-control-protocol.md) and [ADR-0007](../adr/0007-hot-reload.md) are still marked Proposed in their own files, although the protocol and hot reload work.
* **Structure rules:** 150 lines per file and 80 per function, checked by `scripts/structure_audit.py`.

## 2. Blockers and status

| Item | Status | Effect on the editor |
| :--- | :--- | :--- |
| Bevy 0.20 upgrade ([M-0047](../roadmap/phase-5/M-0047.md)) | Complete | none |
| Control protocol and hot reload ([M-0043](../roadmap/phase-5/M-0043.md)) | Complete, first pass | the editor adds its own `editor.*` handlers |
| Loader extraction ([M-0046](../roadmap/phase-4/M-0046.md)) | Planned | needed for element-level rebuild; the first slice rebuilds whole tiles and does not wait for it |
| Modding layout (M-0031), creator tooling (M-0033) | Planned; no milestone files yet | needed for the content pack manager |
| Script editors ([M-0055](../roadmap/phase-6/M-0055.md), [M-0056](../roadmap/phase-6/M-0056.md)) | Specified | the editor's Script tab, later slices |
| Procedural builder ([M-0181](../roadmap/phase-14/M-0181.md), OPTS-145) | Proposed | after the editor shell |
| Scenario editor ([M-0172](../roadmap/phase-18/M-0172.md)) | Proposed, not approved | later slices |
| Vehicle profile ([M-0135](../roadmap/phase-14/M-0135.md), [M-0136](../roadmap/phase-14/M-0136.md)) | Proposed | one schema, see ADR-0060 |

## 3. Vertical slices

Each slice ends with the full gate (`cargo test --workspace --all-features --no-fail-fast`) and `scripts/structure_audit.py check`. Estimates in working weeks for one developer are guesses (❓).

| Slice | Scope | Exit criterion | Estimate |
| :--- | :--- | :--- | :--- |
| **S0** Decisions and specs | Revise the four content specs (`content-maps`, `content-assets`, `content-vehicles`, `content-transport`) and `architecture.md` §1 and §3 under ADR-0059 and ADR-0060, in one change | no page requires writing an OMSI format or a byte-for-byte OMSI round trip | 1–2 wk |
| **S1** Native tile loop, headless | `opts-edit` (pure); native `MapTile` with TOML in `opts-model`; a one-tile importer in `opts-importer`; move-object command with undo; atomic save; native load source; native hot reload | a scripted test imports a tile, moves an object, saves, reloads, and the SHA-256 manifest of the installation is unchanged | 4–6 wk |
| **S2** Editor shell | `AppState::Editor` and the editor's Bevy code in `opts-game`; viewport on the game renderer; outliner and inspector from `opts-gui`; `editor.open`, `editor.select`, `editor.run`, `editor.save` | an agent drives S1 through the control protocol | 4–6 wk |
| **S3** Project and journal | `project.opts.toml`, the `content/` folder, journal, backups, schema registry with a coverage test | a save killed mid-write recovers | 3–4 wk |
| **S4** Objects across tiles | placement, deletion, ID allocation, delete transaction, validation rules REF and SYN | 1,000 placements, undo all, byte-equal native tile | 3 wk |
| **S5** Splines | native spline writer, spline tool, snapping | chain-gradient invariant holds on drawn splines | 6–8 wk |
| **S6** Terrain and light maps | terrain brushes, light-map bake; needs the terrain spec gaps closed | seams validate clean | 6 wk |
| **S7** Assets | native meshes, textures, WAV sound, spline profiles | imported assets load and render | 8 wk |
| **S8** Vehicles | native vehicle files on the shared `VehicleProfile` schema | an imported vehicle drives unchanged | 8–10 wk |
| **S9** Transport and the `.hof` database | the new SQLite crate, timetables, routes | a route edit is visible in the bus board | 8 wk |
| **S10** Packaging and polish | export, add to OPTS content, documentation | the package installs into OPTS' own content directory | 4–6 wk |

Total: about 45–60 working weeks, roughly 12–18 months part-time. Low confidence.

## 4. First sprints

**Sprint 1 (2 weeks):** S0 specs; native tile types with serde and a TOML round-trip test in `opts-model`; a one-tile importer in `opts-importer` with a test on a reference tile; the `opts-edit` skeleton; the M-0046 Phase A inventory of `omsi_world` types (documents only).

**Sprint 2 (2 weeks):** the move command and undo with property tests; atomic save with failure injection, in a temporary directory under `CARGO_TARGET_TMPDIR`; the native load source; the native hot-reload kind; a headless integration test with the installation hash.

## 5. Risks

1. **Scope creep.** Signal: a slice's exit criterion moves twice. Mitigation: slices 1 and 2 ship before any new content type.
2. **Loader coupling.** M-0046 is planned. Signal: no Phase A list by mid-January. Mitigation: slice 1 rebuilds whole tiles.
3. **Format gaps.** Open ❓ fields in the specs. Signal: importer failures in the corpus report. Mitigation: `Raw` fields, preserved unchanged.
4. **Spec drift.** Active pages still describe OMSI writers until S0 is done. Signal: "byte for byte" in an editor page. Mitigation: S0 first.
5. **Layer rules.** Mitigated by ADR-0060: no new Bevy crate, no code in `opts-core`.
6. **Structure limits.** Signal: `structure_audit.py check` fails. Mitigation: small modules from the start.
7. **Clean room and protected meshes.** Signal: an export path touches decoded meshes. Mitigation: read-only enforcement in the document layer.
8. **Shared machine.** Builds are serialised through `scripts/locked.py`. Mitigation: small test crates.

## 6. Extensions beyond the current specs

Ranked by value against effort and risk. All of them fit ADR-0059: they write native files only.

1. **"Explain this file" inspector.** Read-only; shows what OPTS reads from an OMSI file, field by field, with a link to the spec page. Low effort; it can ship alongside slice 1.
2. **Playtest and replay loop.** Records the journal and the game state for replays and regression checks. Needs S2 and S3.
3. **Content pack manager.** Installs, enables and orders native packages in OPTS' content directories, with dependency checks. Needs the modding milestone M-0031.
4. **Scenario and challenge editor (M-0172).** Scenarios in TOML. Its scoring must not fork the ticket model. Needs M-0051 and M-0101.
5. **Route and timetable editor on SQLite.** The `.hof` database of ADR-0059 §5. High effort. Needs S9.
6. **Procedural generator (OPTS-145, M-0181).** Houses, streets, walkways and trees as native files. Needs S2.
7. **Bus-board and ticket-printer layout designer.** Built on the translated `.hof` structure. Tracked under M-0169. Needs item 5.

## 7. Open questions (not yet answered)

The native-layout questions from the 2026-12-09 research remain open. Recommended answers are given.

1. Persistent map-wide spline IDs? **Decided (0063):** new native splines get a UUID version 7; imported splines keep their OMSI integer ID; integer IDs are 1 to i64::MAX; one unique ID space; the next free ID is stored in the native manifest.
2. PNG light maps and ground masks, pending the channel and orientation checks? *Recommended: yes.*
3. PNG textures decoded from installed textures, in a user's own project only (never in the repository or in pull requests)? *Recommended: yes.*
4. WAV as the native sound format until a size budget exists? *Recommended: yes.*
5. One change to revise the four content specs under ADR-0059 (slice S0)? *Recommended: yes.*
