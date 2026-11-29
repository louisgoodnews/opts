# 📖 Glossary

> **This glossary has moved.** The shared vocabulary now lives in the [OPTS Knowledge Hub](../knowledge/README.md). Each hub entry cites its spec page, report or code location. Start with the [hub README](../knowledge/README.md), then the four glossary files:
>
> - [Engine and project](../knowledge/glossary/engine-and-project.md): Bevy, crates, process terms, coordinate frames
> - [Maps and traffic](../knowledge/glossary/maps-and-traffic.md): tiles, paths, lanes, timetables, transit terms
> - [Vehicles and scripts](../knowledge/glossary/vehicles-and-scripts.md): vehicle files, script constructs, repaints, sound, passengers
> - [OMSI files](../knowledge/glossary/omsi-files.md): file types, keys and structure words
>
> The rows below are kept so that old links still land. Where the hub defines a term, the row links to it. Where the hub does not, the row gives the corrected definition.

---

## 🏗️ Project Terminology

| Term | Definition | Notes |
| :--- | :--- | :--- |
| **OPTS** | Open Public Transport Simulator: a Rust simulator that loads OMSI 2 assets. | [Hub](../knowledge/glossary/engine-and-project.md#opts) · [Introduction](introduction.md) |
| **ADR** | Architecture Decision Record: a document that records one architectural decision, its context and consequences. | [Hub](../knowledge/glossary/engine-and-project.md#adr) · [ADR folder](adr/) |
| **Clean-Room Reverse Engineering** | Documenting a proprietary format from black-box observation and public knowledge, without decompiling, disassembling or inspecting OMSI binaries, with provenance logged for each fact. | [Hub](../knowledge/glossary/engine-and-project.md#clean-room-reverse-engineering) · [ADR-0002](adr/0002-clean-room-policy.md) |
| **DDD** | Documentation-Driven Development: writing the specification before the implementation code. | [Hub](../knowledge/glossary/engine-and-project.md#ddd) · defined in [Introduction](introduction.md) |
| **Milestone (M-NNNN)** | A unit of work that groups related tasks toward one goal. Named `M-` and a four-digit number. | [Hub](../knowledge/glossary/engine-and-project.md#milestone-m-nnnn) · [Roadmap](roadmap/README.md) |
| **Phase** | A stage of the roadmap that contains several milestones. | [Hub](../knowledge/glossary/engine-and-project.md#phase) · [Roadmap](roadmap/README.md) |

---

## 🚌 OMSI 2 & Asset Formats

| Term | Definition | Notes |
| :--- | :--- | :--- |
| **OMSI** | OMSI 2 (Omnibus Simulator 2): a proprietary commercial bus simulator. All format pages describe it. OPTS does not distribute its assets. | Not yet in the hub. [ADR-0002](adr/0002-clean-room-policy.md) names the product. |
| **`.o3d`** | Proprietary binary mesh format for OMSI models. Its frame is left-handed and Y-up. | [Hub](../knowledge/glossary/omsi-files.md#o3d) · [Spec](formats/binary/o3d.md) |
| **`.sco`** | Scenery object file: meshes, materials, collision, traffic paths, traffic-light timing, lights and particles for one 3D object. | [Hub](../knowledge/glossary/omsi-files.md#sco) · [Spec](formats/text/sco.md) |
| **`.sli`** | Spline file: a 2D profile that is extruded along a spline to make roads, rails, fences and similar. | [Hub](../knowledge/glossary/omsi-files.md#sli) · [Spec](formats/text/sli.md) |
| **`.bus` / `.cfg`** | `.bus` defines a vehicle (identity, assets, script list). `.cfg` is a family of files, such as `model.cfg` (model hierarchy) and `paths.cfg`. | [Hub: `.bus`](../knowledge/glossary/omsi-files.md#bus) · [Hub: `.cfg`](../knowledge/glossary/omsi-files.md#cfg) · [Spec](formats/text/vehicles/bus.md) |
| **`.hof`** | The operating data of one bus. One bus model can serve many maps by swapping its hof. | [Hub](../knowledge/glossary/omsi-files.md#hof) · [Spec](formats/text/vehicles/hof.md) |
| **`.dds`** | DirectDraw Surface texture. If a `.bmp` is missing, OMSI loads a `.dds` with the same base name. | [Hub](../knowledge/glossary/omsi-files.md#dds) · [Spec](formats/textures.md) |
| **`.osc`** | OMSI Script: the vehicle-logic language (lights, doors, engine), written in stack-based RPN. | [Hub](../knowledge/glossary/omsi-files.md#osc) · [Spec](formats/text/vehicles/osc.md). A lexer, compiler and VM exist in `opts-sim`; the spec status is 🟢 Specified. |
| **IBIS** | On-board bus information system for routes, stops and announcements. The expansion of the name is not in any spec or code yet. | [Hub](../knowledge/glossary/vehicles-and-scripts.md#ibis) |
| **Spline** | A curve that the editor lays. A `.sli` profile is extruded along it. | [Hub](../knowledge/glossary/maps-and-traffic.md#spline) |
| **Scenery Object** | A placed world object, such as a building, tree, bus stop, junction, traffic light or rail switch. | [Hub](../knowledge/glossary/maps-and-traffic.md#scenery-object) · defined by [`.sco`](formats/text/sco.md) |

---

## 🎨 Bevy & Rust Ecosystem

| Term | Definition | Notes |
| :--- | :--- | :--- |
| **Bevy** | A Rust game engine built on an ECS architecture. OPTS renders with it. | [Hub](../knowledge/glossary/engine-and-project.md#bevy) · [ADR-0001](adr/0001-why-bevy-and-rust.md) |
| **ECS** | Entity Component System: entities are IDs, components are data, systems run the logic. | [Hub](../knowledge/glossary/engine-and-project.md#ecs) |
| **Entity** | An ID in the Bevy ECS with no data of its own. | [Hub](../knowledge/glossary/engine-and-project.md#entity) |
| **Component** | Data attached to an entity. Components hold handles to assets such as `Mesh` and `Image`. | [Hub](../knowledge/glossary/engine-and-project.md#component) |
| **System** | A function that runs over the entities that have given components. Example: `articulation_system` in `crates/opts-bevy/src/articulation/system.rs`. | [Hub](../knowledge/glossary/engine-and-project.md#system) |
| **Plugin** | A module that adds systems and resources to an `App`. `opts-bevy` has no single plugin; each module has its own, such as `ArticulationPlugin`. | [Hub](../knowledge/glossary/engine-and-project.md#plugin) |
| **AssetLoader** | A Bevy trait that loads a file format into an asset. For example, `XAssetLoader` loads `.x` meshes in `crates/opts-bevy/src/loader.rs`. | [Hub](../knowledge/glossary/engine-and-project.md#assetloader) |
| **Bundle** | A group of components that are added together. Bevy 0.20 has no `SpriteBundle`; `Sprite` is a component. | [Hub](../knowledge/glossary/engine-and-project.md#bundle) |
| **App** | The Bevy structure that holds the ECS World, the schedules and the plugins. | [Hub](../knowledge/glossary/engine-and-project.md#app) |
| **Crate** | A Rust package (library or binary). OPTS is a workspace of crates. | [Hub](../knowledge/glossary/engine-and-project.md#crate) |
| **Workspace** | A Cargo manifest grouping (`[workspace] members`) that shares one `Cargo.lock` and `target` directory. It is not a Cargo feature. | [Hub](../knowledge/glossary/engine-and-project.md#workspace) |

---

## 🚏 Public Transport & Simulation

| Term | Definition | Notes |
| :--- | :--- | :--- |
| **GTFS** | General Transit Feed Specification: a standard for public transport schedules and geodata. | [Hub](../knowledge/glossary/maps-and-traffic.md#gtfs) · [Spec](formats/map/gtfs.md) (long-term target) |
| **Route** | A lane path through the network, used by pathfinding. OMSI calls a bus service a *line*. | [Hub](../knowledge/glossary/maps-and-traffic.md#route) |
| **Trip** | A template for a run pattern in OMSI (`.ttp`). A single journey is a *run*. | [Hub](../knowledge/glossary/maps-and-traffic.md#trip) |
| **Stop** | A place where passengers board or alight. In OMSI files, a busstop. | [Hub](../knowledge/glossary/maps-and-traffic.md#stop) |
| **Dwell Time** | Time a vehicle spends stopped at a stop. | [Hub](../knowledge/glossary/maps-and-traffic.md#dwell-time) |
| **Headway** | Time between consecutive vehicles on the same route. | [Hub](../knowledge/glossary/maps-and-traffic.md#headway) |
| **Deadheading** | Vehicle movement without passengers, for example to or from a depot. | [Hub](../knowledge/glossary/maps-and-traffic.md#deadheading) |
| **Depot** | A facility where vehicles are stored, maintained and dispatched. | [Hub](../knowledge/glossary/maps-and-traffic.md#depot) |
| **RAPTOR** | Round-Based Public Transit Routing: a transit routing algorithm. Not implemented; the roadmap names it as an option. | [Hub](../knowledge/glossary/maps-and-traffic.md#raptor) · [Phase 10](roadmap/phase-10/README.md) |

---

## 📐 Coordinate Systems & Math

| Term | Definition | Notes |
| :--- | :--- | :--- |
| **Z-up** | A frame in which +Z points up. It is not the OMSI mesh frame, which is Y-up. | [Hub](../knowledge/glossary/engine-and-project.md#z-up) |
| **Y-up** | A frame in which +Y points up. This is the OMSI mesh frame and the OPTS engine frame. | [Hub](../knowledge/glossary/engine-and-project.md#y-up) · [Spec](architecture/coordinates.md) |
| **Right-Handed** | A frame in which the cross product of X and Y points to +Z. The OPTS engine frame is right-handed. | [Hub](../knowledge/glossary/engine-and-project.md#right-handed) |
| **Left-Handed** | A frame in which the cross product of X and Y points to -Z. The OMSI mesh frame is left-handed. World-space handedness is open (Q-M01). | [Hub](../knowledge/glossary/engine-and-project.md#left-handed) · [Spec](architecture/coordinates.md) |
