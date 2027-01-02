# OPTS World and content authoring — vision extension

Status: discussion draft, 2027-01-02. Owner-confirmed direction is distinguished from proposed implementation. This document corrects the scope of the earlier universal simulation platform proposal; it is not an accepted ADR or roadmap commitment.

## Product identity (confirmed)

OPTS is an immersive public transport simulation platform, not a general-purpose game engine or a tool for publishing unrelated games. Its ambition is to simulate complex environments, including complete cities, in which public transport operates. The available world is bounded by maps supplied by content creators. Psychology is relevant to UI/UX design, not a dedicated simulation or research domain.

Players may experience the same underlying world as bus or train drivers, passengers, pedestrians, dispatchers, operators and other appropriate roles. Support three optional game modes: role-based simulation, free sandbox and career. The modes define player rules and progression, not separate world implementations.

## OPTS World (confirmed direction)

Maps can be geographically positioned on a virtual planet using world coordinates. Compatible neighboring maps can be connected. Profiles resolve competing maps occupying the same location, following the existing project concept of map-specific settings profiles. The existing profile implementation must be inspected before deciding whether infrastructure can be shared.

A missing connection means no traversable connection. Unmapped gaps are not procedurally filled. Players must teleport between disconnected regions. Geographic proximity alone does not establish connectivity.

The owner supports a shared world clock with adaptive simulation detail: distant active regions can continue at reduced fidelity while nearby regions receive detailed simulation. Define time zones, event ordering, state handoff and persistence explicitly. A shared clock does not imply physical travel between disconnected regions.

### Proposed implementation contracts

- World manifest: planet/reference frame, map identifiers and versions, geographic footprint, orientation, dependencies and profile selection.
- Separate global high-precision coordinates from local rendering and physics coordinates; choose coordinate reference systems and transforms through an ADR.
- Explicit typed boundary connectors for roads, rail and pedestrian paths, with geometry, direction, units, network compatibility and stable identifiers.
- Treat connectivity as a graph; route only through validated edges. Teleportation is a distinct player operation, not a transport network edge.
- Validate overlapping footprints, connector compatibility, missing dependencies and conflicting versions before activation.
- Preserve standalone maps and investigate opt-in georeferencing of imported OMSI maps without altering their licensing boundaries.
- Define streaming, cross-boundary entity ownership, persistent state and coarse-to-fine simulation transitions. Avoid duplicate vehicles or passengers and lost scheduled events.
- Propose separate world composition and map settings semantics, with shared profile infrastructure where justified.

## Agent-assisted content creation (owner feature request)

A machine-operable CLI protocol should allow an AI agent to create maps, buildings and vehicles and provide their functional behavior using Anima. The same authoring capabilities should be available to human creators and conventional automation. This is a content pipeline for OPTS, not a general game development SDK.

### Proposed protocol

Use a versioned, documented command and data contract, with structured JSON requests/results, stable identifiers, machine-readable diagnostics, capability discovery and explicit schema versions. A CLI may expose one-shot commands and an optional session transport; choose the transport after reviewing existing editor, SDK, scripting and Anima work. Commands below are illustrative, not implemented syntax.

| Illustrative operation | Responsibility |
| --- | --- |
| opts content capabilities | Discover supported operations and schema versions |
| opts content init | Create a native content workspace |
| opts map create / edit | Define terrain, roads, tracks, stops, buildings and world placement |
| opts asset create / import | Create or import building and vehicle geometry and resources |
| opts anima attach | Bind Anima behavior to a content entity |
| opts content validate | Validate geometry, references, behavior, dependencies and world connectors |
| opts content preview | Produce inspectable previews and simulation diagnostics |
| opts content test | Execute headless behavioral scenarios |
| opts content pack | Produce a versioned native content package |

Prefer declarative edit operations and transactions over arbitrary source modification. Support dry runs, deterministic output where feasible, undo or rollback, idempotency where appropriate, and actionable error codes. Provide explicit workspace boundaries, resource budgets and permission controls; do not allow generated scripts arbitrary host access. Publishing and overwriting existing content require explicit authorization.

### Geometry and behavior

Keep visual geometry, semantic metadata and executable behavior separable but linked by stable entity and component identifiers. Reuse the existing native content model and investigate Blender integration for geometry creation and editing rather than inventing a second modeling engine.

Anima should provide functional behavior through its supported interfaces. The following are target examples, not claims about current Anima capabilities:

- Building: doors, lights, access points and operating schedules.
- Vehicle: doors, controls, displays, lighting and operational state transitions.
- Map: signals, traffic controls, stop infrastructure and interactive objects.

Validate bindings, units, references, lifecycle and resource usage. Reuse the existing scripting architecture and VBL/Anima work; do not introduce a competing language without an explicit decision.

### Example workflow

An agent receives a request to create a small bus depot. It initializes a workspace, creates terrain and access roads, imports or generates permitted geometry, defines parking positions and network connectors, attaches supported Anima behavior to gates and lights, validates the package, runs headless scenarios, and returns a preview and diagnostics for human review. Only approved content is published. Preserve provenance and asset licenses; never redistribute proprietary OMSI assets.

## Proposed incremental milestones

1. Inspect existing map profiles, native schemas, importer, editor/SDK plans, Anima and scripting interfaces; document reuse opportunities and gaps.
2. Define world coordinates, profile composition and explicit connectors; demonstrate two small connected maps and a disconnected teleport destination.
3. Establish shared time and persistent state across regions, then validate adaptive simulation detail.
4. Define a minimal versioned CLI authoring protocol and implement a small native building with an Anima-controlled interaction.
5. Extend the same protocol to a vehicle and a small map with validated world connectors, headless tests and packaging.
6. Demonstrate an agent completing the full authoring loop without manual file surgery; measure reproducibility, diagnostics and usability.

These are proposed milestones, not scheduled roadmap phases. Integrate accepted work through existing ADR, issue and local CI processes.

## Open decisions

- Exact planetary coordinate model and support for fictional planets.
- Connector matching and tolerances, teleport rules in career mode, and profile/save compatibility.
- Adaptive simulation fidelity and guarantees for distant regions.
- CLI transport, transaction semantics, geometry tooling, and actual Anima host capabilities.
- Content package distribution, trust and approval model.

The core product remains immersive public transport simulation. Content creation and OPTS World extend that product rather than changing it into a general-purpose engine.
