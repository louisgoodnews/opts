# ADR-0060: Editor implementation decisions (layers, writers, vehicle schema, sequencing, the `.hof` crate)

| Metadata | Value |
| :--- | :--- |
| **ADR ID** | 0060 |
| **Status** | ✅ Accepted 2026-12-09 (the owner answered yes to all five questions of the strategy report) |
| **Date** | 2026-12-09 |
| **Deciders** | Project lead |
| **Supersedes** | Parts of [ADR-0008](0008-editor-mode.md) (decision 1: the `opts-editor` crate) and of `editor/architecture.md` §1 and §3 (writers in `opts-core`) |
| **Superseded by** | None |
| **Builds on** | [ADR-0059](0059-native-formats-read-only-omsi.md), [strategy](../editor/implementation-strategy.md) |

---

## 📌 Context

The editor strategy report of 2026-12-09 raised five questions that the specs left open or that conflict with the layer rules. The owner's answers are recorded here so that the editor specs and the milestones can follow them.

## ✅ Decision

1. **No `opts-editor` crate.** `opts-edit` is pure: documents, commands, undo, schema, validation and the project model, with no Bevy dependency. The editor's Bevy code (viewport, panels, `AppState::Editor`) lives in `opts-game`, which is one of the three crates allowed to depend on Bevy outside `opts-bevy` and `opts-gui` (CLAUDE.md §9).
2. **Writers leave `opts-core`.** `opts-core` stays a facade with no code (CONTRIBUTING.md). Native writers live in `opts-model` (the data types and their TOML/SQLite form) and `opts-edit` (the editing side). The lossless import reader stays in `opts-omsi` (ADR-0059).
3. **One vehicle schema.** `VehicleProfile` from [M-0136](../roadmap/phase-14/M-0136.md) is the single vehicle schema. The native vehicle work of the editor (E4) extends it and does not define a second one.
4. **Sequencing.** M-0046 Phase A (the inventory and plan of the loader types, documents only) starts now. The first editor vertical slice (native tile loop, slice S1) starts after the current Phase 12 work. *Amended 2026-12-09 by [docs/decisions/0062](../../decisions/0062-editor-s1-start-and-loader-home.md): the owner lifted this wait; S1 starts now.*
5. **The `.hof` crate.** The route, timetable and `.hof` database is a new L2 crate that uses `rusqlite` (already in the workspace). Its name is chosen when slice S9 starts.

## 🔁 Consequences

- `editor/architecture.md` §1 and §3 and [ADR-0008](0008-editor-mode.md) decision 1 are revised to match, together with the four content specs listed in [strategy](../editor/implementation-strategy.md) (slice S0).
- Milestone M-0051 gets its slices from the strategy page; its crate list no longer includes `opts-editor`.
- Work that depends on the `.hof` crate (the bus-board and ticket-printer designer) is tracked under M-0169, as the strategy report found.

## ❓ Still open

- The five native-layout questions of 2026-12-09 (persistent spline IDs, PNG light maps and masks, PNG textures in a user's own project, WAV sound, one revision of the content specs). They are listed in [strategy](../editor/implementation-strategy.md) and are not decided here.
