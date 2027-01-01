# Glossary: engine and project

| Metadata | Value |
| :--- | :--- |
| **Scope** | Bevy terms as OPTS uses them; the OPTS crate layers and named crates; project process terms (ADR, issues, milestones, phases, gates, hooks); coordinate frames; the Rust terms the docs use |
| **Date** | 2026-12-14 |
| **Status** | 🟡 Draft, first pass by one glossary editor; not yet reviewed |
| **Strategy** | [strategy.md](../strategy.md) (sections 3, 5 and 7 apply to every entry here) |
| **Home** | [Knowledge hub](../README.md) |

This file is the one the other glossary files cite for identifiers, evidence tags and coordinate frames. It does not repeat the spec pages; it points to them.

**Read first:** the coordinate entries ([Coordinate frame](#coordinate-frame), [Mesh space](#mesh-space), [World and tile space](#world-and-tile-space)) carry an open question, Q-M01, and two sources disagree about it. The entries say so and do not settle it.

## How to read the tags

Tags follow [strategy section 3.1](../strategy.md). The tags used in this file:

| Tag | Used here for |
| :---: | :--- |
| **[C]** | A grep or count over the repository, with the command and the date given in the entry. |
| **[H]** | A file read in full or in part. The file name and line are given. For Bevy 0.20 this means the upstream source in the local cargo registry (`bevy_*-0.20.1`), which is not an OPTS file. |
| **[K]** | A fact about what OPTS code or manifests do, with `crate/path:line`. |
| **[M]** | A Mutation Kit result with its test ID. OPTS-098 is open, so each `[M]` here is a claim the spec makes, not a verified result (see [Mutation Kit](#mutation-kit)). |
| **❓** | Unverified, with a Q-ID that would settle it. Where no Q-ID exists, the entry says so. |

Status markers are those of [strategy section 5.2](../strategy.md): 🟢 Specified, 🟡 Draft, 🔴 Not specified, ⚪ Not used in code. Bevy and Rust entries are 🟡 because their definition comes from upstream source, not from a spec page of this project.

Where a homonym exists, the entry carries a "Not to be confused with" line. The Event, Plugin and Spline homonyms are listed in [strategy section 5.4](../strategy.md).

---

## Index

| Term | Sub-domain | Kind | Status |
| :--- | :--- | :--- | :---: |
| [App](#app) | Bevy | Bevy concept | 🟡 |
| [Asset](#asset) | Bevy | Bevy concept | 🟡 |
| [AssetLoader](#assetloader) | Bevy | Bevy concept | 🟡 |
| [Bevy](#bevy) | Bevy | Bevy concept | 🟡 |
| [Bundle](#bundle) | Bevy | Bevy concept | 🟡 |
| [Component](#component) | Bevy | Bevy concept | 🟡 |
| [ECS](#ecs) | Bevy | Bevy concept | 🟡 |
| [Entity](#entity) | Bevy | Bevy concept | 🟡 |
| [Event (Bevy)](#event-bevy) | Bevy | Bevy concept | 🟡 |
| [Message (Bevy)](#message-bevy) | Bevy | Bevy concept | 🟡 |
| [Plugin](#plugin) | Bevy | Bevy concept | 🟡 |
| [Resource](#resource) | Bevy | Bevy concept | 🟡 |
| [Schedule](#schedule) | Bevy | Bevy concept | 🟡 |
| [System](#system) | Bevy | Bevy concept | 🟡 |
| [opts-bevy](#opts-bevy) | OPTS crates and layers | OPTS concept | 🟢 |
| [opts-core](#opts-core) | OPTS crates and layers | OPTS concept | 🟢 |
| [opts-debugger](#opts-debugger) | OPTS crates and layers | OPTS concept | 🟡 |
| [opts-game](#opts-game) | OPTS crates and layers | OPTS concept | 🟢 |
| [opts-gui](#opts-gui) | OPTS crates and layers | OPTS concept | 🟢 |
| [opts-importer](#opts-importer) | OPTS crates and layers | OPTS concept | 🟢 |
| [opts-l10n](#opts-l10n) | OPTS crates and layers | OPTS concept | 🟢 |
| [opts-model](#opts-model) | OPTS crates and layers | OPTS concept | 🟢 |
| [opts-omsi family](#opts-omsi-family) | OPTS crates and layers | OPTS concept | 🟢 |
| [opts-sim](#opts-sim) | OPTS crates and layers | OPTS concept | 🟢 |
| [opts-traffic family](#opts-traffic-family) | OPTS crates and layers | OPTS concept | 🟢 |
| [OPTS](#opts) | OPTS crates and layers | Project name | 🟢 |
| [Engine access gating](#engine-access-gating) | OPTS crates and layers | OPTS concept | 🟡 |
| [Facade crate](#facade-crate) | OPTS crates and layers | OPTS concept | 🟢 |
| [Layer](#layer) | OPTS crates and layers | OPTS concept | 🟢 |
| [Leaf adapter](#leaf-adapter) | OPTS crates and layers | OPTS concept | 🟡 |
| [Crate graph](#crate-graph) | Process | Project process | 🟢 |
| [ADR](#adr) | Process | Abbreviation | 🟢 |
| [Agent worktree (coding session)](#agent-worktree-coding-session) | Process | Project process | 🟢 |
| [Board](#board-docsplanningboardmd) | Process | Project process | 🟢 |
| [Budget (per-crate line budget)](#budget-per-crate-line-budget) | Process | Project process | ⚪ |
| [Clean-room reverse engineering](#clean-room-reverse-engineering) | Process | Project process | 🟢 |
| [DDD](#ddd) | Process | Abbreviation | 🟢 |
| [Evidence tag](#evidence-tag) | Process | Project process | 🟡 |
| [Field report item (R-NN)](#field-report-item-r-nn) | Process | Project process | 🟢 |
| [Hook](#hook) | Process | Project process | 🟢 |
| [OPTS-NNN](#iss-nnn) | Process | Project process | 🟢 |
| [Milestone (M-NNNN)](#milestone-m-nnnn) | Process | Project process | 🟢 |
| [Mutation Kit](#mutation-kit) | Process | Project process | 🟡 |
| [Phase](#phase) | Process | Project process | 🟢 |
| [Q-ID](#q-id) | Process | Project process | 🟢 |
| [Roadmap (ROADMAP.md)](#roadmap-roadmapmd) | Process | Project process | 🟢 |
| [Status marker](#status-marker) | Process | Project process | 🟢 |
| [Structure gate](#structure-gate) | Process | Project process | 🟢 |
| [Coordinate frame](#coordinate-frame) | Coordinate frames | Coordinate system | 🟡 |
| [Engine space](#engine-space) | Coordinate frames | Coordinate system | 🟡 |
| [Entity space](#entity-space) | Coordinate frames | Coordinate system | 🟡 |
| [Left-handed](#left-handed) | Coordinate frames | Coordinate system | 🟡 |
| [Mesh space](#mesh-space) | Coordinate frames | Coordinate system | 🟡 |
| [Right-handed](#right-handed) | Coordinate frames | Coordinate system | 🟡 |
| [World and tile space](#world-and-tile-space) | Coordinate frames | Coordinate system | 🟡 |
| [Y-up](#y-up) | Coordinate frames | Coordinate system | 🟡 |
| [Z-up](#z-up) | Coordinate frames | Coordinate system | 🟡 |
| [binrw](#binrw) | Rust | Rust crate | ⚪ |
| [Crate](#crate) | Rust | Rust term | 🟡 |
| [Feature flag](#feature-flag) | Rust | Rust term | 🟡 |
| [nom](#nom) | Rust | Rust crate | ⚪ |
| [Re-export](#re-export) | Rust | Rust term | 🟡 |
| [Workspace](#workspace) | Rust | Rust term | 🟡 |

---

## Bevy

### App

| Field | Value |
| :--- | :--- |
| **Kind** | Bevy concept |
| **Domain** | Engine and project |
| **Definition** | The Bevy value a program builds, adds plugins and systems to, and runs. |
| **Spec** | - |
| **Report** | - |
| **Code home** | `crates/opts-game/src/app.rs` (`add_engine_plugins`, checked by grep, 2026-12-14) |
| **Evidence** | [H] `bevy_app-0.20.1/src/app.rs:85` (`pub struct App`); [K] `crates/opts-game/src/app.rs:17-22` |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, code, glossary editor |
| **Related** | [Plugin](#plugin), [Schedule](#schedule) |

- **Project usage.** The game's start-up adds engine plugins to an `App`. Headless runs use `MinimalPlugins` with a run loop; windowed runs use the default plugins [K].
- **Change from the old glossary.** The old entry says the App holds the World, Schedules and Plugins. That list was not checked in this pass and is not repeated here.

### Asset

| Field | Value |
| :--- | :--- |
| **Kind** | Bevy concept |
| **Domain** | Engine and project |
| **Definition** | A value Bevy stores once and refers to through a handle, such as a mesh or an image. |
| **Spec** | - |
| **Report** | - |
| **Code home** | `crates/opts-bevy/src/loader.rs` (loaders, checked by grep, 2026-12-14) |
| **Evidence** | [H] `bevy_asset-0.20.1/src/lib.rs:454` (`pub trait Asset`); [H] `bevy_mesh-0.20.0/src/mesh.rs:228` (`Mesh` derives `Asset`) |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | [Component](#component): a `Mesh3d` component holds a handle to a `Mesh` asset (`bevy_mesh-0.20.0/src/components.rs:103`). OMSI asset content (game data) is not this term; see ADR-0002. |
| **Verified** | 2026-12-14, code, glossary editor |
| **Related** | [AssetLoader](#assetloader) |

- **Change from the old glossary.** The old entry gives `Mesh` and `Texture` as components. `Mesh` is an asset. `Texture` was not checked in Bevy source (strategy section 8.2, Bevy API row).

### AssetLoader

| Field | Value |
| :--- | :--- |
| **Kind** | Bevy concept |
| **Domain** | Engine and project |
| **Definition** | The Bevy trait that turns the bytes of one file type into an asset. |
| **Spec** | - |
| **Report** | - |
| **Code home** | `crates/opts-bevy/src/loader.rs` and `crates/opts-bevy/src/scenery/loader.rs` (checked by grep, 2026-12-14) |
| **Evidence** | [H] `bevy_asset-0.20.1/src/loader.rs:32` (`pub trait AssetLoader`); [K] the impls listed below |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, code, glossary editor |
| **Related** | [Asset](#asset), [opts-bevy](#opts-bevy) |

- **Project usage.** OPTS implements `AssetLoader` for `O3dAssetLoader` (`loader.rs:33`), `XAssetLoader` (`:76`), `DdsAssetLoader` (`:138`), `OptsImageLoader` (`:164`), `ScoAssetLoader` (`scenery/loader.rs:37`) and `SliAssetLoader` (`scenery/loader.rs:71`) [K].

### Bevy

| Field | Value |
| :--- | :--- |
| **Kind** | Bevy concept (engine name) |
| **Domain** | Engine and project |
| **Definition** | The Rust game engine that OPTS uses for rendering, input and its ECS runtime. |
| **Spec** | [ADR-0001](../../src/adr/0001-why-bevy-and-rust.md) |
| **Report** | - |
| **Code home** | `Cargo.toml` line 293 (`bevy = { version = "0.20", ... }`, checked by grep, 2026-12-14) |
| **Evidence** | [K] root `Cargo.toml:293`; [K] `Cargo.lock` resolves `bevy_ecs` 0.20.1; [H] ADR-0001 line 33 |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [ECS](#ecs), [Engine space](#engine-space) |

- **Version.** The manifest asks for 0.20 (`Cargo.toml:293`). The lock file resolves `bevy_ecs` 0.20.1. The local cargo registry holds `bevy_app`, `bevy_asset` and `bevy_ecs` at 0.20.1, and `bevy_mesh` and `bevy_sprite` at 0.20.0; each entry cites the registry version of its crate [H].
- **Decision.** ADR-0001 chose Bevy and says "latest stable version" at its date [H].

### Bundle

| Field | Value |
| :--- | :--- |
| **Kind** | Bevy concept |
| **Domain** | Engine and project |
| **Definition** | A Bevy trait for a set of components that are added to an entity together. |
| **Spec** | - |
| **Report** | [03 §2](../reports/03-terminology-audit.md) (the `SpriteBundle` example) |
| **Code home** | - (no `derive(Bundle)` in `crates/`, checked by grep, 2026-12-14) |
| **Evidence** | [H] `bevy_ecs-0.20.1/src/bundle/mod.rs:202` (`pub unsafe trait Bundle`); [C] `grep -rn 'derive(Bundle' crates` gives 0 matches, 2026-12-14; [K] `crates/opts-bevy/src/model.rs:109` (doc comment only) |
| **Status** | 🟡 Draft (changed) |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, code, glossary editor |
| **Related** | [Component](#component) |

- **Change from the old glossary.** The old example `SpriteBundle` does not exist in `bevy_sprite-0.20.0`. `Sprite` is a component (`bevy_sprite-0.20.0/src/sprite.rs:17`) [H]. `PbrBundle` is named only in a doc comment at `crates/opts-bevy/src/model.rs:109`, which is stale [K].

### Component

| Field | Value |
| :--- | :--- |
| **Kind** | Bevy concept |
| **Domain** | Engine and project |
| **Definition** | Data attached to an entity; a type that implements the Bevy `Component` trait. |
| **Spec** | - |
| **Report** | [03 §2](../reports/03-terminology-audit.md) |
| **Code home** | `crates/opts-bevy/src/model.rs` and others (checked by grep, 2026-12-14) |
| **Evidence** | [H] `bevy_ecs-0.20.1/src/component/mod.rs:530` (`pub trait Component`); [C] `grep -rl 'derive(.*Component' crates` lists 163 files, 2026-12-14; [C] `grep -rl Mesh3d crates` lists 40 files, 2026-12-14 |
| **Status** | 🟡 Draft (changed) |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | [Asset](#asset), [Resource](#resource) |
| **Verified** | 2026-12-14, code, glossary editor |
| **Related** | [Entity](#entity), [ECS](#ecs) |

- **Change from the old glossary.** The old examples `Mesh` and `Texture` are assets. `Mesh3d` is the component that holds a `Mesh` handle [H].

### ECS

| Field | Value |
| :--- | :--- |
| **Kind** | Bevy concept |
| **Domain** | Engine and project |
| **Definition** | Entity-component-system: entities are IDs, components are data, systems run logic over matching components. |
| **Spec** | [ADR-0001](../../src/adr/0001-why-bevy-and-rust.md) (line 34) |
| **Report** | - |
| **Code home** | - |
| **Evidence** | [H] ADR-0001 line 34 (the choice) |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | Entity Component System |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec, glossary editor |
| **Related** | [Entity](#entity), [Component](#component), [System](#system), [Schedule](#schedule) |

### Entity

| Field | Value |
| :--- | :--- |
| **Kind** | Bevy concept |
| **Domain** | Engine and project |
| **Definition** | An ID in the Bevy world that owns components and carries no data of its own. |
| **Spec** | - |
| **Report** | - |
| **Code home** | - |
| **Evidence** | [H] `bevy_ecs-0.20.1/src/entity/mod.rs:424` (`pub struct Entity`) |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | [Entity space](#entity-space) (a coordinate frame for OMSI vehicle data; the word is used in both senses in the spec) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Component](#component) |

### Event (Bevy)

| Field | Value |
| :--- | :--- |
| **Kind** | Bevy concept |
| **Domain** | Engine and project |
| **Definition** | The Bevy `Event` trait: a value delivered at once to observers that are triggered for it. |
| **Spec** | - |
| **Report** | [03 §5](../reports/03-terminology-audit.md) (Event, row 5) |
| **Code home** | - (no `derive(Event)` in `crates/`, checked by grep, 2026-12-14) |
| **Evidence** | [H] `bevy_ecs-0.20.1/src/event/mod.rs:89` (`pub trait Event`); [C] `grep -rl 'derive(Event' crates` gives 0 files, 2026-12-14 |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | Observer event |
| **Not to be confused with** | [Message (Bevy)](#message-bevy), which is the buffered type OPTS uses. **Event (OMSI)**, the script output `(T.L.name)`, is in [vehicles-and-scripts.md](vehicles-and-scripts.md). |
| **Verified** | 2026-12-14, code, glossary editor |
| **Related** | [Message (Bevy)](#message-bevy) |

- **Project usage.** OPTS uses `Message` for its buffered events; no code derives `Event` [C].

### Message (Bevy)

| Field | Value |
| :--- | :--- |
| **Kind** | Bevy concept |
| **Domain** | Engine and project |
| **Definition** | A value written to a buffer and read later by systems, through the Bevy `Message` trait. |
| **Spec** | [bus script integration, D6](../../src/architecture/bus-script-integration.md) (design: script events as messages) |
| **Report** | [03 §5](../reports/03-terminology-audit.md) (Event, row 5) |
| **Code home** | `crates/opts-bevy/src/hot_reload/events/messages.rs:6` (checked by grep, 2026-12-14) |
| **Evidence** | [H] `bevy_ecs-0.20.1/src/message/mod.rs:100` (`pub trait Message`); [C] `grep -rl 'derive(Message' crates` lists 18 files, 2026-12-14 |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | [Event (Bevy)](#event-bevy) |
| **Verified** | 2026-12-14, code, glossary editor |
| **Related** | [Event (Bevy)](#event-bevy) |

- **Project usage.** Script events are still raised into a name list: `VehicleScripts.raised: Vec<String>` (`crates/opts-bevy/src/vehicle_script/system.rs`), which keeps only the name [H, from the design page]. The move to a message with a payload is a design, not code: [event system](../../src/architecture/event-system.md) is 🟡 and says "No code written" [H].

### Plugin

| Field | Value |
| :--- | :--- |
| **Kind** | Bevy concept |
| **Domain** | Engine and project |
| **Definition** | A Bevy unit of setup: a type implementing `Plugin` that is added to an `App`. |
| **Spec** | - |
| **Report** | [03 §5](../reports/03-terminology-audit.md) (Plugin, row 6) |
| **Code home** | `crates/opts-bevy/src/plugin.rs`; `crates/opts-game/src/app.rs` (checked by grep, 2026-12-14) |
| **Evidence** | [H] `bevy_app-0.20.1/src/plugin.rs:57` (`pub trait Plugin`); [C] `grep -rl 'impl Plugin' crates/opts-game/src` lists 45 files, 2026-12-14; [K] `crates/opts-bevy/src/plugin.rs:25,48,76,90,119` (five plugin types) |
| **Status** | 🟡 Draft (changed) |
| **Open** | Strategy section 8.2, "Plugin root" (whether a root plugin exists outside `opts-bevy`) |
| **Aliases** | Bevy plugin |
| **Not to be confused with** | **OMSI plug-in**, a native DLL-backed extension declared by a `.opl` file, see [omsi-files.md](omsi-files.md). |
| **Verified** | 2026-12-14, code, glossary editor |
| **Related** | [App](#app), [opts-bevy](#opts-bevy) |

- **Change from the old glossary.** The old entry says "`opts-bevy` is a Plugin". The crate root `crates/opts-bevy/src/lib.rs` has no plugin type [03 §2, grep]. Its plugins are `OptsMeshPlugin`, `OptsMaterialPlugin`, `OptsCoordsPlugin`, `OptsSceneryPlugin` and `OptsAssetPlugin` in `plugin.rs`, and many more in other modules [K].

### Resource

| Field | Value |
| :--- | :--- |
| **Kind** | Bevy concept |
| **Domain** | Engine and project |
| **Definition** | A value stored once in the world rather than on an entity, through the Bevy `Resource` trait. |
| **Spec** | - |
| **Report** | - |
| **Code home** | - (checked by grep, 2026-12-14) |
| **Evidence** | [H] `bevy_ecs-0.20.1/src/resource.rs:87` (`pub trait Resource: Component {}`); [C] `grep -rl 'derive(.*Resource' crates` lists 178 files, 2026-12-14 |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | [Component](#component). In bevy_ecs 0.20.1 the `Resource` trait has `Component` as its supertrait [H]. |
| **Verified** | 2026-12-14, code, glossary editor |
| **Related** | [ECS](#ecs) |

### Schedule

| Field | Value |
| :--- | :--- |
| **Kind** | Bevy concept |
| **Domain** | Engine and project |
| **Definition** | A Bevy object that holds an ordered set of systems and runs them when it is executed. |
| **Spec** | - |
| **Report** | - |
| **Code home** | `crates/opts-game/src/app.rs:144` (`add_systems(Update, ...)`, checked by grep, 2026-12-14) |
| **Evidence** | [H] `bevy_ecs-0.20.1/src/schedule/schedule.rs:393` (`pub struct Schedule`); [K] `crates/opts-game/src/app.rs:144`; [K] `PostUpdate` in `crates/opts-bevy/src/plugin.rs` |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | Named schedules such as `Update` and `PostUpdate` |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, code, glossary editor |
| **Related** | [System](#system), [App](#app) |

### System

| Field | Value |
| :--- | :--- |
| **Kind** | Bevy concept |
| **Domain** | Engine and project |
| **Definition** | A unit of logic that runs over entities or resources that match its parameters; a Rust function in OPTS. |
| **Spec** | - |
| **Report** | [03 §2](../reports/03-terminology-audit.md) (`move_vehicles_system` row) |
| **Code home** | `crates/opts-bevy/src/articulation/system.rs:17` (`articulation_system`, checked by grep, 2026-12-14) |
| **Evidence** | [H] `bevy_ecs-0.20.1/src/system/system.rs:45` (`pub trait System`); [C] `grep -rn 'move_vehicles' crates` gives no matches, 2026-12-14 |
| **Status** | 🟡 Draft (changed) |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, code, glossary editor |
| **Related** | [Schedule](#schedule), [Component](#component) |

- **Change from the old glossary.** The old example `move_vehicles_system` does not exist in the repository. `articulation_system` is the real example [C].

---

## OPTS crates and layers

### opts-bevy

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept (crate) |
| **Domain** | Engine and project |
| **Definition** | The layer 2 crate that adapts OMSI assets and coordinates to Bevy: loaders, mesh and material conversion, ECS components. |
| **Spec** | [crate graph](../../src/architecture/crate-graph.md) (inventory) |
| **Report** | - |
| **Code home** | `crates/opts-bevy/src/lib.rs`, `plugin.rs`, `loader.rs`, `mesh.rs`, `coords/` (checked by ls, 2026-12-31) |
| **Evidence** | [K] `crates/opts-bevy/Cargo.toml` declares `bevy`; [H] crate graph inventory row for `opts-bevy` |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Engine access gating](#engine-access-gating), [AssetLoader](#assetloader), [Plugin](#plugin) |

- **Doc disagreement.** `crates/opts-bevy/src/lib.rs` says the crate bridges data "parsed by `opts-core`". The crate graph names the OMSI readers as `opts-omsi-*` behind the `opts-omsi` facade. The crate graph is used here.

### opts-core

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept (facade crate) |
| **Domain** | Engine and project |
| **Definition** | A temporary facade that re-exports `opts-omsi` and `opts-l10n` at the old `opts_core::` paths. |
| **Spec** | [ADR-0014](../../src/adr/0014-data-model-separation.md) (accepted 2026-10-19) |
| **Report** | [03 §2](../reports/03-terminology-audit.md) (closing note: missing from the glossary) |
| **Code home** | `crates/opts-core/src/lib.rs` (checked by read, 2026-12-31) |
| **Evidence** | [K] `crates/opts-core/src/lib.rs`: `pub use opts_l10n as l10n;` and `pub use opts_omsi::{formats, setvars};`; [H] ADR-0014 status |
| **Status** | 🟢 Specified (changed: no longer the parser crate) |
| **Open** | - |
| **Aliases** | `opts_core::` (old module path) |
| **Not to be confused with** | [opts-omsi family](#opts-omsi-family), where the parsers now live |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Facade crate](#facade-crate) |

- **Spec disagreement.** Format pages still name `opts-core` as the parser crate (strategy section 6.1, OPTS-103). The code in this entry is what the hub follows (strategy section 3.3).

### opts-debugger

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept (development toolkit) |
| **Domain** | Engine and project |
| **Definition** | A development toolkit crate for inspecting a run; no game crate depends on it. |
| **Spec** | [OPTS-096](../../planning/issues/epics/OPTS-096-epic-opts-debugger-toolkit.md) (open) |
| **Report** | `docs/dev/research/opts-debugger-2026-11-26.md` (exists, checked by ls, 2026-12-31) |
| **Code home** | `crates/opts-debugger/` (modules `frames`, `escapes`, `timing`, `bundle`, `trace`, `client`; checked by ls, 2026-12-31) |
| **Evidence** | [K] `crates/opts-debugger/src/lib.rs` (module list); [K] root `Cargo.toml:155` (workspace member); [C] `grep -ln opts-debugger crates/*/Cargo.toml` finds only the crate's own manifest, 2026-12-31 |
| **Status** | 🟡 Draft |
| **Open** | OPTS-096 stage 2 (owner's decision on scope and placement) |
| **Aliases** | - |
| **Not to be confused with** | `opts-cli`, the existing control-protocol client. OPTS-096 decision 3 says the debugger has its own client and does not reuse `opts-cli`. |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [OPTS-NNN](#iss-nnn) |

- **Doc disagreement.** OPTS-096 says "research first; no code" at its stage 1. The crate exists with six modules [K] (`frames` and `escapes` are implemented; the other four are skeletons, as its module doc says), and `crate-graph.md` line 614 calls it a skeleton, with no tool yet. The entry records both and does not settle which stage the crate is in.

### opts-game

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept (application) |
| **Domain** | Engine and project |
| **Definition** | The layer 3 game binary and composition root: it wires the engine crates and the OMSI source together. |
| **Spec** | [crate graph](../../src/architecture/crate-graph.md) (invariant 1 names it the composition root) |
| **Report** | - |
| **Code home** | `crates/opts-game/src/main.rs` (calls `opts_game::run()`, checked by read, 2026-12-31) |
| **Evidence** | [K] `crates/opts-game/Cargo.toml` `[[bin]] name = "opts-game"`; [K] root `Cargo.toml:20` depends on `opts-game`; [H] crate graph |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | The root package `opts` (the top-level `Cargo.toml`), which depends on `opts-game` and does not add logic [K] |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Layer](#layer), [Engine access gating](#engine-access-gating) |

### opts-gui

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept (crate) |
| **Domain** | Engine and project |
| **Definition** | The layer 2 crate of Material Design 3 tokens and reusable Bevy UI widgets. |
| **Spec** | [crate graph](../../src/architecture/crate-graph.md) (inventory) |
| **Report** | - |
| **Code home** | `crates/opts-gui/` (checked by ls, 2026-12-31) |
| **Evidence** | [H] crate graph inventory row for `opts-gui`; [C] `opts-gui` is among the 5 crates that declare `bevy` (see [Engine access gating](#engine-access-gating)) |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Engine access gating](#engine-access-gating) |

### opts-importer

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept (crate) |
| **Domain** | Engine and project |
| **Definition** | The crate that converts legacy OMSI content (`opts-omsi`) into the native model (`opts-model`). |
| **Spec** | [ADR-0014](../../src/adr/0014-data-model-separation.md); [crate graph](../../src/architecture/crate-graph.md) invariant 1 |
| **Report** | - |
| **Code home** | `crates/opts-importer/Cargo.toml` (checked by grep, 2026-12-31) |
| **Evidence** | [K] `crates/opts-importer/Cargo.toml` depends on `opts-omsi` and `opts-model`; [H] crate graph invariant 1 ("the only crate that depends on both") |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [opts-model](#opts-model), [opts-omsi family](#opts-omsi-family) |

### opts-l10n

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept (crate) |
| **Domain** | Engine and project |
| **Definition** | The layer 1 crate for localisation: a Fluent-subset parser, language packs and checks, with no OMSI content. |
| **Spec** | [crate graph](../../src/architecture/crate-graph.md) (inventory); [ADR-0014](../../src/adr/0014-data-model-separation.md) (moved out of `opts-core`) |
| **Report** | - |
| **Code home** | `crates/opts-l10n/` (checked by ls, 2026-12-31) |
| **Evidence** | [H] crate graph inventory row; [K] `crates/opts-l10n/Cargo.toml` does not declare `bevy` (grep, 2026-12-31) |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | `opts_l10n::` (path) |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [opts-core](#opts-core) |

### opts-model

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept (crate) |
| **Domain** | Engine and project |
| **Definition** | The layer 1 crate of the native content model and its TOML form, with no OMSI knowledge. |
| **Spec** | [ADR-0014](../../src/adr/0014-data-model-separation.md); [crate graph](../../src/architecture/crate-graph.md) |
| **Report** | - |
| **Code home** | `crates/opts-model/` (checked by ls, 2026-12-31) |
| **Evidence** | [H] crate graph diagram, `opts_model` node ("Native content model & TOML form", "No OMSI knowledge") |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | [opts-omsi family](#opts-omsi-family), the legacy readers. The two share only `opts-types` (crate graph, invariant 1). |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [opts-importer](#opts-importer) |

### opts-omsi family

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept (crate family) |
| **Domain** | Engine and project |
| **Definition** | The `opts-omsi-*` crates (26 in the workspace on 2026-12-31) that read OMSI files, behind the `opts-omsi` facade. |
| **Spec** | [ADR-0014](../../src/adr/0014-data-model-separation.md); [crate graph](../../src/architecture/crate-graph.md) |
| **Report** | - |
| **Code home** | `crates/opts-omsi-binary` and 25 other `crates/opts-omsi-*` directories (checked by ls, 2026-12-31) |
| **Evidence** | [C] `ls crates | grep -c '^opts-omsi-'` gives 26, 2026-12-31; [C] none of the 26 declares `bevy` (grep of `crates/opts-omsi*/Cargo.toml`, 2026-12-31); [H] ADR-0014 |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | Legacy OMSI readers |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Leaf adapter](#leaf-adapter), [opts-core](#opts-core), [Layer](#layer) |

- **Doc disagreement.** `crates/opts-omsi/src/lib.rs` describes parsers and names `opts-vfs` and `opts-assets` for file I/O [H]. Neither crate is in the workspace [C]. The `opts-omsi` source is a re-export: `formats/mod.rs` has 32 lines, almost all `pub use` [H].

### opts-sim

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept (crate) |
| **Domain** | Engine and project |
| **Definition** | The layer 2 crate of vehicle physics and kinematics, with no Bevy dependency. |
| **Spec** | [ADR-0005](../../src/adr/0005-crate-architecture.md); [crate graph](../../src/architecture/crate-graph.md) |
| **Report** | - |
| **Code home** | `crates/opts-sim/Cargo.toml` (no `bevy`, checked by grep, 2026-12-31) |
| **Evidence** | [K] manifest has no `bevy`; [H] crate graph inventory row |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Engine access gating](#engine-access-gating) |

### opts-traffic family

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept (crate family) |
| **Domain** | Engine and project |
| **Definition** | The five `opts-traffic*` crates: AI road traffic, the lane graph, the lane density model, timetable logic (`-schedule`) and traffic weather. |
| **Spec** | [crate graph](../../src/architecture/crate-graph.md) (inventory) |
| **Report** | - |
| **Code home** | `crates/opts-traffic`, `-density`, `-lanes`, `-schedule`, `-weather` (checked by ls, 2026-12-31) |
| **Evidence** | [C] `ls crates | grep -c '^opts-traffic'` gives 5, 2026-12-31; [C] none declares `bevy` (grep, 2026-12-31); [H] crate graph inventory |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Layer](#layer) |

- The layers of the five crates differ. Read the layer of each in the crate graph's inventory; this entry does not give one layer for the family.

### OPTS

| Field | Value |
| :--- | :--- |
| **Kind** | Project name |
| **Domain** | Engine and project |
| **Definition** | Open Public Transport Simulator: the project's name, an open-source simulator in Rust that loads OMSI 2 assets. |
| **Spec** | [introduction](../../src/introduction.md) |
| **Report** | - |
| **Code home** | root `Cargo.toml` `description` field (checked by read, 2026-12-31) |
| **Evidence** | [K] root `Cargo.toml` `description = "Open Public Transport Simulator - Bringing OMSI 2 assets to the Bevy engine."` |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Bevy](#bevy) |

### Engine access gating

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept (rule) |
| **Domain** | Engine and project |
| **Definition** | The rule that only listed crates may declare `bevy` as a dependency. |
| **Spec** | [crate graph](../../src/architecture/crate-graph.md), "Invariant Boundary Rules", item 4 |
| **Report** | - |
| **Code home** | `crates/*/Cargo.toml` (checked by grep, 2026-12-31) |
| **Evidence** | [C] `grep -ln '^bevy\s*=\|^bevy\.workspace' crates/*/Cargo.toml` lists 5 crates, 2026-12-31: `opts-bevy-core`, `opts-bevy`, `opts-game-state`, `opts-game`, `opts-gui` |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | Engine gating (invariant 4) |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Layer](#layer), [opts-bevy](#opts-bevy) |

- **Doc disagreement.** Invariant 4 names `opts-bevy`, `opts-gui` and `opts-game`. Its amendments add `opts-game-state` (OPTS-064 stage 2) and `opts-bevy-core` (OPTS-127). The grep also finds `opts-ambient-occlusion` and `opts-anti-alias`, which no amendment names. The entry does not settle whether the rule or the manifests are wrong.

### Facade crate

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept |
| **Domain** | Engine and project |
| **Definition** | A crate whose library mainly re-exports items from other crates, so older paths still resolve. |
| **Spec** | [ADR-0014](../../src/adr/0014-data-model-separation.md) (for `opts-core`) |
| **Report** | - |
| **Code home** | `crates/opts-core/src/lib.rs`; `crates/opts-omsi/src/formats/mod.rs`; `crates/opts-challenge/src/lib.rs`; `crates/opts-game-state/src/lib.rs` (checked by read, 2026-12-31) |
| **Evidence** | [K] the four files above; [H] crate graph marks `opts-omsi`, `opts-omsi-text`, `opts-challenge`, `opts-core` as facades |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | Facade |
| **Not to be confused with** | [Re-export](#re-export), the Rust mechanism that a facade uses |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [opts-core](#opts-core), [opts-omsi family](#opts-omsi-family) |

### Layer

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept |
| **Domain** | Engine and project |
| **Definition** | One of four ranks, 0 to 3, into which every crate is placed; a crate may not depend on a higher layer. |
| **Spec** | [crate graph](../../src/architecture/crate-graph.md) (layers, "strict, unidirectional 4-tier"); [ADR-0005](../../src/adr/0005-crate-architecture.md) (accepted) |
| **Report** | - |
| **Code home** | `crates/*/Cargo.toml` (checked by read, 2026-12-14) |
| **Evidence** | [H] crate graph, "Architecture Layers" section; [H] ADR-0005 decision 1 to 4 |
| **Status** | 🟢 Specified (changed) |
| **Open** | - |
| **Aliases** | Tier |
| **Not to be confused with** | The seven layers of [ADR-0003](../../src/adr/0003-layered-crate-architecture.md) (superseded by ADR-0005, its status line) |
| **Verified** | 2026-12-14, spec, glossary editor |
| **Related** | [Leaf adapter](#leaf-adapter), [Engine access gating](#engine-access-gating) |

- **Layers named in the spec.** Layer 0, foundations and diagnostics; layer 1, shared types, native model and legacy readers; layer 2, simulation and engine bridges; layer 3, applications and tools [H].

### Leaf adapter

| Field | Value |
| :--- | :--- |
| **Kind** | OPTS concept |
| **Domain** | Engine and project |
| **Definition** | A crate at the edge of the OMSI reading code that engine crates may not newly depend on; here `opts-omsi`. |
| **Spec** | [crate graph](../../src/architecture/crate-graph.md), invariant 1 |
| **Report** | - |
| **Code home** | `crates/opts-omsi/` ([opts-omsi family](#opts-omsi-family)) |
| **Evidence** | [H] crate graph invariant 1; [H] `docs/dev/omsi-uses-known.txt` is the ratchet (named in `opts-core/src/lib.rs`) |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [opts-omsi family](#opts-omsi-family) |

- **Status detail.** The rule is written. Existing uses remain and are counted by the ratchet. The entry does not give a count of uses; none was taken in this pass.

---

## Process

### Crate graph

| Field | Value |
| :--- | :--- |
| **Kind** | Project process |
| **Domain** | Engine and project |
| **Definition** | The page that lists each crate's layer and dependencies, and a script that checks the page against the workspace. |
| **Spec** | [crate graph](../../src/architecture/crate-graph.md) |
| **Report** | - |
| **Code home** | `scripts/crate_graph.py` (`--check`, run by the hook; checked by ls, 2026-12-31) |
| **Evidence** | [K] `scripts/pre-commit` line 91 |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Layer](#layer), [Hook](#hook) |

### ADR

| Field | Value |
| :--- | :--- |
| **Kind** | Abbreviation |
| **Domain** | Engine and project |
| **Definition** | Architecture Decision Record: a numbered file that records one decision, its context and its consequences. |
| **Spec** | [ADR-0005](../../src/adr/0005-crate-architecture.md) (accepted) |
| **Report** | - |
| **Code home** | `docs/src/adr/` (checked by ls, 2026-12-31) |
| **Evidence** | [H] `docs/src/adr/` lists 0001 to 0016, 0059, 0060, 0061 and `template.md`; [H] ADR-0003 status "🔄 Superseded by ADR-0005" |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | `ADR-NNNN` |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Layer](#layer) |

### Agent worktree (coding session)

| Field | Value |
| :--- | :--- |
| **Kind** | Project process |
| **Domain** | Engine and project |
| **Definition** | A Git worktree and branch `agent/<topic>` that one coding session works in, created by a script. |
| **Spec** | [CONTRIBUTING](../../../CONTRIBUTING.md) line 117 |
| **Report** | - |
| **Code home** | `scripts/agent-worktree.sh` (checked by ls, 2026-12-31) |
| **Evidence** | [H] CONTRIBUTING.md line 117 (`scripts/agent-worktree.sh <topic>` creates `agent/<topic>`) |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | `agent/<topic>` branch; `opts-wt-<topic>` folder |
| **Not to be confused with** | Agent (simulation), an AI road user, in [maps-and-traffic.md](maps-and-traffic.md). The hub never uses bare "agent" for a coding session. |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Hook](#hook) |

### Board (docs/planning/BOARD.md)

| Field | Value |
| :--- | :--- |
| **Kind** | Project process |
| **Domain** | Engine and project |
| **Definition** | The work board of items with checkbox markers; a script checks it against the roadmap pages. |
| **Spec** | - |
| **Report** | - |
| **Code home** | `docs/planning/BOARD.md`; `scripts/roadmap_audit.py` (checked by ls, 2026-12-31) |
| **Evidence** | [C] `grep -c '^- \[x\]' docs/planning/BOARD.md` gives 195, `'^- \[ \]'` gives 74, `'^- \[~\]'` gives 117, 2026-12-31; [K] `scripts/pre-commit` line 88 |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | BOARD |
| **Not to be confused with** | [Roadmap](#roadmap-roadmapmd) (the phases and milestones) |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Milestone](#milestone-m-nnnn), [Phase](#phase) |

### Budget (per-crate line budget)

| Field | Value |
| :--- | :--- |
| **Kind** | Project process |
| **Domain** | Engine and project |
| **Definition** | A per-crate ceiling on code lines, checked by the structure gate. The owner dropped it on 2026-11-27. |
| **Spec** | [OPTS-034](../../planning/issues/gaps/OPTS-034-total-line-budget.md) (status row) |
| **Report** | - |
| **Code home** | - (the file named in OPTS-034 was removed; checked by ls, 2026-12-31) |
| **Evidence** | [H] OPTS-034 status: "superseded: the owner dropped the per-crate total budget on 2026-11-27 (`6780c232`)"; [C] `ls docs/dev/crate-budget.txt` finds no file, 2026-12-31 |
| **Status** | ⚪ Not used in code (removed) |
| **Open** | - |
| **Aliases** | Total-line budget |
| **Not to be confused with** | [Structure gate](#structure-gate). The per-file and per-function ratchets stay (OPTS-034). Budget figures in BOARD.md entries from 2026-11-22 to 2026-11-25 are history. |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Structure gate](#structure-gate) |

### Clean-room reverse engineering

| Field | Value |
| :--- | :--- |
| **Kind** | Project process |
| **Domain** | Engine and project |
| **Definition** | Documenting a proprietary format from observed behaviour and public knowledge, without decompiling, disassembling or copying the code. |
| **Spec** | [ADR-0002](../../src/adr/0002-clean-room-policy.md) (section 2 forbidden table; section 5 provenance logging) |
| **Report** | - |
| **Code home** | - |
| **Evidence** | [H] ADR-0002 section 2 table (decompilation, disassembly, source leakage, code copying, asset distribution); [H] strategy section 3.4 (the hub's own rules) |
| **Status** | 🟢 Specified (changed) |
| **Open** | - |
| **Aliases** | Clean-room |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Evidence tag](#evidence-tag) |

- **Change from the old glossary.** The old entry says "without ever looking at the original proprietary source code". ADR-0002 also forbids decompiling and disassembling OMSI's executables (section 2). The hub's writers do not open OMSI binaries (strategy section 3.4, item 1). The old entry omits the provenance rule (section 5). This entry is not legal advice (strategy section 2).

### DDD

| Field | Value |
| :--- | :--- |
| **Kind** | Abbreviation |
| **Domain** | Engine and project |
| **Definition** | Documentation-Driven Development: the specification is written before the code. |
| **Spec** | [introduction](../../src/introduction.md) (line 63 defines it) |
| **Report** | [03 §3](../reports/03-terminology-audit.md) (the old glossary linked to the vision page, which does not define it) |
| **Code home** | - |
| **Evidence** | [H] `docs/src/introduction.md` line 63 |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | Documentation-Driven Development |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Roadmap](#roadmap-roadmapmd) |

### Evidence tag

| Field | Value |
| :--- | :--- |
| **Kind** | Project process |
| **Domain** | Engine and project |
| **Definition** | A bracketed or symbol mark on a claim that says what kind of source stands behind it. |
| **Spec** | [strategy section 3.1](../strategy.md) (the hub's nine tags) |
| **Report** | [03 §Terms this report introduces](../reports/03-terminology-audit.md) |
| **Code home** | - |
| **Evidence** | [H] `docs/src/formats/overview.md`, the tag legend (K, M and R are now in it, per OPTS-098) |
| **Status** | 🟡 Draft |
| **Open** | OPTS-098 (partly resolved 2026-11-29: the legend and headers were reconciled; the mutation records are not in the repository, owner decision) |
| **Aliases** | Tag |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec, glossary editor |
| **Related** | [Mutation Kit](#mutation-kit), [Q-ID](#q-id) |

### Field report item (R-NN)

| Field | Value |
| :--- | :--- |
| **Kind** | Project process |
| **Domain** | Engine and project |
| **Definition** | An item of the project's hands-on field report of 2026-10-13, numbered `R-NN`. |
| **Spec** | - |
| **Report** | - |
| **Code home** | - |
| **Evidence** | [H] `docs/src/quality/field-report-2026-10-13.md` contains `R-17` (grep, 2026-12-31) |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | R-item |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec, glossary editor |
| **Related** | [Evidence tag](#evidence-tag) (the `[R]` tag) |

### Hook

| Field | Value |
| :--- | :--- |
| **Kind** | Project process |
| **Domain** | Engine and project |
| **Definition** | A Git hook that runs the project's checks before a commit; here `scripts/pre-commit`. |
| **Spec** | - |
| **Report** | - |
| **Code home** | `scripts/pre-commit`; `scripts/install-hooks.sh` (checked by read, 2026-12-31) |
| **Evidence** | [K] `scripts/install-hooks.sh` line 8 sets `core.hooksPath` to `scripts`; [K] `scripts/pre-commit` lines 75 to 94 (fmt, clippy, rustdoc, roadmap copies, links, roadmap audit, crate graph, structure) |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | pre-commit |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, code, glossary editor |
| **Related** | [Structure gate](#structure-gate), [Crate graph](#crate-graph) |

- `git commit --no-verify` skips the hook (a Git option, not a project rule).

### OPTS-NNN

| Field | Value |
| :--- | :--- |
| **Kind** | Project process |
| **Domain** | Engine and project |
| **Definition** | An issue file `OPTS-NNN-<slug>.md` in `docs/planning/issues/` that records one bug, gap or epic. |
| **Spec** | [OPTS-034](../../planning/issues/gaps/OPTS-034-total-line-budget.md) (example) |
| **Report** | - |
| **Code home** | `docs/planning/issues/` (checked by ls, 2026-12-31) |
| **Evidence** | [H] file names and the header table (Issue, Severity, Milestone, Status) of OPTS-034, OPTS-096, OPTS-097, OPTS-098, OPTS-106 |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | ISS |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec, glossary editor |
| **Related** | [Milestone](#milestone-m-nnnn), [Board](#board-docsplanningboardmd) |

- Status is plain words in the file, for example "open, reported 2026-11-27" or "superseded 2026-11-27 by the owner". The ADR and roadmap status vocabularies differ ([Status marker](#status-marker)).

### Milestone (M-NNNN)

| Field | Value |
| :--- | :--- |
| **Kind** | Project process |
| **Domain** | Engine and project |
| **Definition** | A unit of work with an ID `M-NNNN`, kept in the folder of its phase. |
| **Spec** | [roadmap](../../src/roadmap/README.md) |
| **Report** | - |
| **Code home** | `docs/src/roadmap/phase-999/M-0129.md` (example of the `phase-N/M-NNNN.md` layout; checked by ls, 2026-12-31) |
| **Evidence** | [H] roadmap README phase table, lines 15 to 26 (each phase links its folder `phase-N/`); `docs/src/roadmap/phase-4/` and `phase-999/` each hold a README and milestone files (ls) |
| **Status** | 🟢 Specified (changed: old link fixed) |
| **Open** | - |
| **Aliases** | M-number |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Phase](#phase), [Board](#board-docsplanningboardmd) |

- **Change from the old glossary.** The old entry links `docs/roadmap/`, which does not exist (03 §3, row 4). The folder is `docs/src/roadmap/`.

### Mutation Kit

| Field | Value |
| :--- | :--- |
| **Kind** | Project process (test kit) |
| **Domain** | Engine and project |
| **Definition** | An in-game test kit that gives behavioural results for OMSI, each test with an ID such as T01. |
| **Spec** | [coordinates](../../src/architecture/coordinates.md) (tests T01 and T02); [roadmap phase 1](../../src/roadmap/phase-1/README.md) (line 61, Mutation Kit 2 designed and run) |
| **Report** | [03 §Terms](../reports/03-terminology-audit.md) (its `[M]` definition differs; strategy section 3.1 follows the corpus) |
| **Code home** | - (`opts-mutation-kit` is named in `coordinates.md:107` and is not a workspace crate, checked by ls and Cargo.toml, 2026-12-14) |
| **Evidence** | [M] T01 and T02, as cited by `coordinates.md` lines 24 and 118; [M] T-results for Mutation Kit 2 as cited by `formats/map/tiles.md` line 269 |
| **Status** | 🟡 Draft |
| **Open** | Strategy section 8.2, "Mutation Kit location": the records cannot be located from the repository. Every `[M]` tag is blocked until then (OPTS-098). |
| **Aliases** | Mutation Kit 2 (the second kit) |
| **Not to be confused with** | The mutation-test task prompts under `docs/dev/tasks/`. The word "mutations" also names a module in `crates/opts-game/src/control_configs/` (`mutations.rs`), which this pass did not read; the two are not assumed to be related. |
| **Verified** | 2026-12-14, spec, glossary editor |
| **Related** | [Evidence tag](#evidence-tag), [Coordinate frame](#coordinate-frame) |

- **Claims this entry does not make.** It does not say the mutation tests have been verified. OPTS-098 records that spec headers said "no mutation tests have been run" in four places, and that other pages cite Mutation Kit 2 results. Its 2026-11-29 status says the headers were reconciled; the mutation records are still outside the repository. The version of OMSI used for the tests is not stated here (OPTS-106).

### Phase

| Field | Value |
| :--- | :--- |
| **Kind** | Project process |
| **Domain** | Engine and project |
| **Definition** | A stage of the roadmap, kept in a folder `phase-N` with its README and milestone files. |
| **Spec** | [roadmap](../../src/roadmap/README.md) (phase table) |
| **Report** | - |
| **Code home** | `docs/src/roadmap/phase-*` (checked by ls, 2026-12-31) |
| **Evidence** | [H] roadmap README phase table; [H] ADR-0015 (milestone M-0129 in `phase-999`, a refactoring cycle) |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | [Layer](#layer) (crate rank, a different meaning) |
| **Verified** | 2026-12-31, spec, glossary editor |
| **Related** | [Milestone](#milestone-m-nnnn), [Roadmap](#roadmap-roadmapmd) |

### Q-ID

| Field | Value |
| :--- | :--- |
| **Kind** | Project process |
| **Domain** | Engine and project |
| **Definition** | An open question in a spec, numbered with a prefix, such as `Q-M01` or `Q-OSC-003`. |
| **Spec** | [tiles](../../src/formats/map/tiles.md) (open questions table, line 265 onward) |
| **Report** | [03 §Terms](../reports/03-terminology-audit.md) |
| **Code home** | - |
| **Evidence** | [H] `docs/src/formats/map/tiles.md` line 269 (Q-M01 row) |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | Q-number |
| **Not to be confused with** | - |
| **Verified** | 2026-12-31, spec, glossary editor |
| **Related** | [Coordinate frame](#coordinate-frame), [Evidence tag](#evidence-tag) |

- Each spec page keeps the status of its own Q-IDs. The hub keeps its own table (strategy section 8.2). Strategy section 8.2 lists no central register.

### Roadmap (ROADMAP.md)

| Field | Value |
| :--- | :--- |
| **Kind** | Project process |
| **Domain** | Engine and project |
| **Definition** | The canonical roadmap, `ROADMAP.md` at the repository root; the book's roadmap page is a generated copy. |
| **Spec** | [book roadmap](../../src/roadmap/README.md) (copy); `ROADMAP.md` (canonical, at [the root](../../../ROADMAP.md)) |
| **Report** | - |
| **Code home** | `ROADMAP.md`; `scripts/gen_roadmap_copy.py` (checked by ls, 2026-12-31) |
| **Evidence** | [H] `docs/src/roadmap/README.md` header line 3 ("the book's copy ... which is canonical") |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | [Board](#board-docsplanningboardmd) |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Phase](#phase), [Milestone](#milestone-m-nnnn) |

### Status marker

| Field | Value |
| :--- | :--- |
| **Kind** | Project process |
| **Domain** | Engine and project |
| **Definition** | A symbol that states how mature a page or entry is. The hub uses 🟢, 🟡, 🔴 and ⚪ only. |
| **Spec** | [strategy section 5.2](../strategy.md) |
| **Report** | [03 §Conflicting definitions](../reports/03-terminology-audit.md) (row 11) |
| **Code home** | - |
| **Evidence** | [H] `docs/src/formats/` pages use 🟢 and 🟡; ADRs use ✅ Accepted; roadmap uses checkboxes; ISS uses plain words |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | The ISS status words and the ADR status line, which stay in their own files |
| **Verified** | 2026-12-31, spec, glossary editor |
| **Related** | [OPTS-NNN](#iss-nnn), [ADR](#adr) |

### Structure gate

| Field | Value |
| :--- | :--- |
| **Kind** | Project process |
| **Domain** | Engine and project |
| **Definition** | The check that enforces the file and function size ratchets; run by the hook. |
| **Spec** | [OPTS-034](../../planning/issues/gaps/OPTS-034-total-line-budget.md) (the ratchets that stay) |
| **Report** | - |
| **Code home** | `scripts/structure_audit.py` (`check` command), `scripts/test_structure_audit.py` (checked by ls, 2026-12-14) |
| **Evidence** | [K] `scripts/pre-commit` lines 92 to 95 |
| **Status** | 🟢 Specified |
| **Open** | - |
| **Aliases** | Structure audit |
| **Not to be confused with** | [Budget](#budget-per-crate-line-budget) (dropped 2026-11-27) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Hook](#hook) |

---

## Coordinate frames

The spec for these frames is [coordinates.md](../../src/architecture/coordinates.md) (status 🟡 Draft, last updated 2026-10-05). Its world-space part is blocked on Q-M01.

### Coordinate frame

| Field | Value |
| :--- | :--- |
| **Kind** | Coordinate system |
| **Domain** | Engine and project |
| **Definition** | The axis convention used at one stage of the data pipeline: mesh, entity, world or tile, or engine. |
| **Spec** | [coordinates](../../src/architecture/coordinates.md) |
| **Report** | [03 §Terms](../reports/03-terminology-audit.md) (coordinate frames row) |
| **Code home** | `crates/opts-bevy/src/coords/` (checked by grep, 2026-12-14) |
| **Evidence** | [H] `coordinates.md` lines 14 to 18 (three frames); [K] `crates/opts-bevy/src/coords/convert.rs` |
| **Status** | 🟡 Draft |
| **Open** | Q-M01 (world and tile space) |
| **Aliases** | Axis frame |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Mesh space](#mesh-space), [Entity space](#entity-space), [World and tile space](#world-and-tile-space), [Engine space](#engine-space) |

### Mesh space

| Field | Value |
| :--- | :--- |
| **Kind** | Coordinate system |
| **Domain** | Engine and project |
| **Definition** | The frame of `.o3d` and `.x` mesh vertices: left-handed, Y-up, with +Z forward. |
| **Spec** | [coordinates](../../src/architecture/coordinates.md) (section "OMSI Mesh Space") |
| **Report** | [03 §2](../reports/03-terminology-audit.md) (Z-up and Left-handed rows) |
| **Code home** | `crates/opts-bevy/src/mesh/by_material/builder.rs` (normal Z negated, line 76) and `crates/opts-bevy/src/mesh/o3d_record.rs` (winding reversed, line 45) (checked by read, 2026-12-14) |
| **Evidence** | [M] T01 (axes), as cited by `coordinates.md` lines 24 and 28 to 30; [K] `crates/opts-bevy/src/mesh.rs:3-4` (doc), `mesh/by_material/builder.rs:76` and `mesh/o3d_record.rs:45` (the conversion the spec describes); [H] `crates/opts-omsi-binary/src/formats/o3d/vertex.rs:20` (doc) |
| **Status** | 🟡 Draft (OPTS-098 open for the mutation records) |
| **Open** | OPTS-098 (the T01 and T02 records are not located from the repository; not a Q-ID). World-space handedness is a different frame, see Q-M01. |
| **Aliases** | Mesh frame |
| **Not to be confused with** | [Entity space](#entity-space) (Z-up), [World and tile space](#world-and-tile-space) (open) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Left-handed](#left-handed), [Y-up](#y-up) |

- **Change from the old glossary.** The old glossary says OMSI uses Z-up and left-handed. For mesh space the spec says Y-up and left-handed, with `[M] T01` cited. The old Z-up claim is not kept for this frame.
- **Scope.** The spec applies this frame to `.o3d` and `.x`. The UV convention is not defined here: it is open as Q-TX07 (strategy section 8.2).

### Entity space

| Field | Value |
| :--- | :--- |
| **Kind** | Coordinate system (OMSI vehicle and entity data) |
| **Domain** | Engine and project |
| **Definition** | The frame of vehicle and entity positions from `.bus`, `paths.cfg` and `model.cfg`: X right, Y forward, Z up, right-handed. |
| **Spec** | [coordinates](../../src/architecture/coordinates.md) (section "OMSI Vehicle & Entity Space") |
| **Report** | - |
| **Code home** | `crates/opts-bevy/src/coords/convert.rs:19` (`omsi_to_bevy_pos` maps `(x, y, z)` to `(x, z, -y)`, checked by read, 2026-12-14) |
| **Evidence** | ❓ The spec's axis claim gives no test ID or count and names no Q-ID. [K] `convert.rs:19` implements the spec's matrix. [K] `crates/opts-bevy/src/lib.rs` line 12 (doc: "Right-handed Z-up") |
| **Status** | 🟡 Draft |
| **Open** | No Q-ID exists for this frame. The spec names its sources (`.bus`, `paths.cfg`, `model.cfg`) but gives no test ID or count for the axes. This gap is flagged for the project lead, not settled here. |
| **Aliases** | Vehicle space |
| **Not to be confused with** | [Mesh space](#mesh-space) (Y-up). The same word, Entity, is also a Bevy term ([Entity](#entity)). |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Z-up](#z-up), [Engine space](#engine-space) |

### Engine space

| Field | Value |
| :--- | :--- |
| **Kind** | Coordinate system |
| **Domain** | Engine and project |
| **Definition** | The frame OPTS renders in: right-handed, Y-up, with -Z forward. |
| **Spec** | [coordinates](../../src/architecture/coordinates.md) (section "Bevy Engine Space") |
| **Report** | - |
| **Code home** | `crates/opts-bevy/src/coords/convert.rs:1-19` (doc comment, checked by read, 2026-12-14) |
| **Evidence** | [K] `convert.rs` doc comment ("Y-up: X right, Y up, -Z forward"); [H] `coordinates.md` table |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | Bevy space |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Right-handed](#right-handed), [Y-up](#y-up) |

- **Unverified.** The statement that Bevy itself uses this convention is taken from OPTS's own docs. Bevy's documentation was not read in this pass.

### World and tile space

| Field | Value |
| :--- | :--- |
| **Kind** | Coordinate system |
| **Domain** | Engine and project |
| **Definition** | The frame of map tile positions, with the tile grid in metres; its origin and axis signs are open. |
| **Spec** | [coordinates](../../src/architecture/coordinates.md) (Blocker, "World and Tile Coordinates"); [tiles](../../src/formats/map/tiles.md) (Q-M01) |
| **Report** | [03 open question 4](../reports/03-terminology-audit.md); strategy section 8.2 |
| **Code home** | - |
| **Evidence** | [H] `coordinates.md` line 17 and lines 105 to 112 (open); [H] `tiles.md` line 269 (Q-M01 marked "✅ Confirmed by Mutation Kit 2") |
| **Status** | 🟡 Draft |
| **Open** | **Q-M01**: tile origin, world axis signs, and handedness. Blocking for every world-space entry (strategy section 8.2). |
| **Aliases** | Tile space, map space |
| **Not to be confused with** | [Mesh space](#mesh-space) |
| **Verified** | 2026-12-14, spec, glossary editor |
| **Related** | [Q-ID](#q-id), [Mutation Kit](#mutation-kit) |

- **Doc disagreement, not settled here.** `tiles.md` line 269 says Q-M01 is confirmed: origin at the south-west corner, +X east, +Y north, via Mutation Kit 2. `coordinates.md` lines 17 and 105 to 112 and strategy section 8.2 say it is open. This entry keeps Q-M01 open, as the strategy directs.
- **Handedness** of this frame is part of Q-M01. The old glossary's claim that OMSI is left-handed is not carried over for this frame.

### Left-handed

| Field | Value |
| :--- | :--- |
| **Kind** | Coordinate system (handedness) |
| **Domain** | Engine and project |
| **Definition** | A frame where, with X pointing right and Y up, Z points into the screen. |
| **Spec** | [coordinates](../../src/architecture/coordinates.md) (mesh space) |
| **Report** | [03 §2](../reports/03-terminology-audit.md) (Left-Handed row) |
| **Code home** | `crates/opts-bevy/src/mesh.rs:3` (doc) |
| **Evidence** | [M] T01 (mesh space only, as cited in `coordinates.md`); [K] `mesh.rs:3` |
| **Status** | 🟡 Draft (changed) |
| **Open** | Q-M01 for world and tile space |
| **Aliases** | - |
| **Not to be confused with** | [Right-handed](#right-handed) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Mesh space](#mesh-space) |

- **Change from the old glossary.** The old entry says "OMSI uses this". The spec supports it for mesh space only. World space is open (Q-M01).

### Right-handed

| Field | Value |
| :--- | :--- |
| **Kind** | Coordinate system (handedness) |
| **Domain** | Engine and project |
| **Definition** | A frame where, with X pointing right and Y up, Z points out of the screen toward the viewer. |
| **Spec** | [coordinates](../../src/architecture/coordinates.md) (engine and entity spaces) |
| **Report** | - |
| **Code home** | `crates/opts-bevy/src/coords/convert.rs` (doc) |
| **Evidence** | [H] `coordinates.md` ("Bevy Engine Space", right-handed Y-up); [K] `crates/opts-bevy/src/lib.rs` line 13 (doc) |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | [Left-handed](#left-handed) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Engine space](#engine-space), [Entity space](#entity-space) |

### Y-up

| Field | Value |
| :--- | :--- |
| **Kind** | Coordinate system (up axis) |
| **Domain** | Engine and project |
| **Definition** | A frame whose vertical axis is Y. |
| **Spec** | [coordinates](../../src/architecture/coordinates.md) |
| **Report** | [03 §2](../reports/03-terminology-audit.md) (Y-up row) |
| **Code home** | `crates/opts-bevy/src/mesh.rs` (doc) |
| **Evidence** | [M] T01 for OMSI mesh space; [K] Bevy engine space (see [Engine space](#engine-space)) |
| **Status** | 🟡 Draft (changed) |
| **Open** | Q-M01 for world and tile space |
| **Aliases** | - |
| **Not to be confused with** | [Z-up](#z-up) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Mesh space](#mesh-space) |

- **Change from the old glossary.** The old note says coordinates.md is "planned; blocked on mutation tests". The file exists and is 🟡 Draft. Mesh space is specified; world space is open.

### Z-up

| Field | Value |
| :--- | :--- |
| **Kind** | Coordinate system (up axis) |
| **Domain** | Engine and project |
| **Definition** | A frame whose vertical axis is Z. |
| **Spec** | [coordinates](../../src/architecture/coordinates.md) (entity space) |
| **Report** | [03 §2](../reports/03-terminology-audit.md) (Z-up row); [03 §5](../reports/03-terminology-audit.md) (conflict 4) |
| **Code home** | `crates/opts-bevy/src/coords/convert.rs` |
| **Evidence** | ❓ for OMSI entity space (no test ID; see [Entity space](#entity-space)); [K] convert.rs; [M] T01 contradicts Z-up for OMSI mesh space |
| **Status** | 🟡 Draft (changed) |
| **Open** | Q-M01 for world and tile space; no Q-ID for entity space |
| **Aliases** | - |
| **Not to be confused with** | [Y-up](#y-up) |
| **Verified** | 2026-12-14, spec and code, glossary editor |
| **Related** | [Entity space](#entity-space), [Mesh space](#mesh-space) |

- **Change from the old glossary.** The old entry says Z-up is "used by OMSI". For OMSI mesh space the spec says Y-up [M] T01. The Z-up claim is kept only for entity space, where it has no test ID. World space is open (Q-M01).

---

## Rust

### binrw

| Field | Value |
| :--- | :--- |
| **Kind** | Rust crate (not a project dependency) |
| **Domain** | Engine and project |
| **Definition** | A Rust crate for binary reading and writing. No OPTS crate uses it. |
| **Spec** | [ADR-0014](../../src/adr/0014-data-model-separation.md) (line 139: declared by the old `opts-core`, used nowhere) |
| **Report** | [03 §2](../reports/03-terminology-audit.md) (binrw row) |
| **Code home** | - |
| **Evidence** | [C] `grep -rn '^binrw' Cargo.toml crates/*/Cargo.toml` gives 0 matches, 2026-12-14; [C] `grep -c '"binrw' Cargo.lock` gives 0, 2026-12-14 |
| **Status** | ⚪ Not used in code |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, code, glossary editor |
| **Related** | [nom](#nom) |

- **Change from the old glossary.** The old entry says binrw parses `.o3d`. `.o3d` is parsed by hand-written code over byte slices (for example `crates/opts-omsi-binary/src/formats/o3d/chunks.rs`, `from_le_bytes`, 49 lines containing `from_le_bytes` in `opts-omsi-binary/src`) [C]. ADR-0001 line 47 still recommends it, as a recommendation only [H].

### Crate

| Field | Value |
| :--- | :--- |
| **Kind** | Rust term |
| **Domain** | Engine and project |
| **Definition** | A Rust package, a library or a binary, declared by one `Cargo.toml`. |
| **Spec** | [crate graph](../../src/architecture/crate-graph.md) (inventory) |
| **Report** | - |
| **Code home** | `crates/<name>/Cargo.toml` (checked by ls, 2026-12-31) |
| **Evidence** | [H] crate graph inventory; [K] root `Cargo.toml` `[workspace] members` |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | Package |
| **Not to be confused with** | [Facade crate](#facade-crate), a crate with a role, not a separate Rust kind |
| **Verified** | 2026-12-31, code, glossary editor |
| **Related** | [Workspace](#workspace), [Layer](#layer) |

### Feature flag

| Field | Value |
| :--- | :--- |
| **Kind** | Rust term |
| **Domain** | Engine and project |
| **Definition** | A named Cargo option in a crate's `[features]` table that switches optional code or dependencies on. |
| **Spec** | - |
| **Report** | - |
| **Code home** | `crates/opts-bevy/Cargo.toml:74` (`stream-trace`); `crates/opts-game/Cargo.toml:88` and `:90` (`test-support`, `profile`) (checked by read, 2026-12-31) |
| **Evidence** | [K] the manifest lines above |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | Cargo feature |
| **Not to be confused with** | [Workspace](#workspace). The old glossary called a workspace a Cargo feature; that is wrong. |
| **Verified** | 2026-12-31, code, glossary editor |
| **Related** | - |

### nom

| Field | Value |
| :--- | :--- |
| **Kind** | Rust crate (not a project dependency) |
| **Domain** | Engine and project |
| **Definition** | A parser-combinator crate. No OPTS manifest depends on it; it enters the lock file only through other crates. |
| **Spec** | [ADR-0014](../../src/adr/0014-data-model-separation.md) (line 139) |
| **Report** | [03 §2](../reports/03-terminology-audit.md) (nom row) |
| **Code home** | - |
| **Evidence** | [C] `grep -rn '^nom' Cargo.toml crates/*/Cargo.toml` gives 0 matches, 2026-12-14; [K] `Cargo.lock` lists `nom` 8.0.0 as a dependency of `av1-grain` and `tree_magic_mini` (lines 607 to 615, 8213 to 8219) |
| **Status** | ⚪ Not used in code |
| **Open** | - |
| **Aliases** | - |
| **Not to be confused with** | - |
| **Verified** | 2026-12-14, code, glossary editor |
| **Related** | [binrw](#binrw) |

- **Change from the old glossary.** The old entry says nom parses `.sco`, `.sli` and `.hof`. It does not: those parsers are hand-written over byte or text slices [C].

### Re-export

| Field | Value |
| :--- | :--- |
| **Kind** | Rust term |
| **Domain** | Engine and project |
| **Definition** | A `pub use` that makes an item from another module or crate reachable under this crate's path. |
| **Spec** | [ADR-0014](../../src/adr/0014-data-model-separation.md) |
| **Report** | - |
| **Code home** | `crates/opts-core/src/lib.rs` (`pub use opts_omsi::{formats, setvars};`); `crates/opts-omsi/src/formats/mod.rs` (`pub use opts_omsi_map::formats::chrono;`) (checked by read, 2026-12-31) |
| **Evidence** | [K] the two files above |
| **Status** | 🟡 Draft |
| **Open** | - |
| **Aliases** | Re-export facade |
| **Not to be confused with** | [Facade crate](#facade-crate), the OPTS role built from re-exports |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Facade crate](#facade-crate) |

### Workspace

| Field | Value |
| :--- | :--- |
| **Kind** | Rust term |
| **Domain** | Engine and project |
| **Definition** | A Cargo grouping, declared in the root `Cargo.toml` `[workspace]` table, that puts many crates under one lock file and shared settings. |
| **Spec** | - |
| **Report** | [03 §2](../reports/03-terminology-audit.md) (Workspace row) |
| **Code home** | root `Cargo.toml` `[workspace]` (`resolver = "2"`, `members`, `[workspace.dependencies]`, `[workspace.lints.rust]`) (checked by read, 2026-12-31) |
| **Evidence** | [K] root `Cargo.toml` |
| **Status** | 🟡 Draft (changed) |
| **Open** | - |
| **Aliases** | Cargo workspace |
| **Not to be confused with** | [Feature flag](#feature-flag). The old glossary defined a workspace as a feature. |
| **Verified** | 2026-12-31, spec and code, glossary editor |
| **Related** | [Crate](#crate) |
