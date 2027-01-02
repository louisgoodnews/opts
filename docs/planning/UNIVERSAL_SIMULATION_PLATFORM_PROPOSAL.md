# OPTS platform — consolidated strategic direction

Status: discussion draft, 2027-01-02. Supersedes the original universal simulation proposal. Not an accepted ADR or committed roadmap.

## Product boundary

OPTS is a comprehensive public transport simulation platform, including the complex urban and regional worlds in which transport operates. It is not a general-purpose game engine, psychology research platform or life simulator. Psychology informs UI/UX only. Preserve clean-room OMSI compatibility and the open-source ethos.

## Confirmed direction

- World: creator-authored maps, global coordinates, profiles for overlaps, explicit connections and teleportation between disconnected maps; shared time and adaptive fidelity. Autonomous city growth is deferred.
- Simulation: realism by default, scenario-start simplified vehicle controls, multimodal transport, anonymous schedule-driven population, historical and regional profiles, weather, disruptions, acoustics, modular technical systems and optional detailed utility networks.
- Player: sandbox, scenario and career modes; independent roles and perspectives; realistic professional qualifications, no personal property or finance progression. Optional player-hosted multiplayer without owner-operated servers.
- Creator and Anima: extensible native geometric and functional kits, native Blender support, geospatial import, shared human/agent authoring CLI and programmable behavior.
- Hub and Connect: open content distribution and external runtime integrations; no mandatory central infrastructure.
- Operations and Analytics: autonomous operators, contracts, markets, manual and automated transport planning, replay, statistics, headless and batch execution.
- Presentation: internationalization, accessibility, visual style freedom and primary desktop cross-platform support.

Detailed companion vision documents in this branch elaborate these decisions and distinguish proposed implementation details from owner-confirmed scope.

## Architecture transition

Inventory existing crates, event mechanisms, scripting host interfaces and governance before extracting shared contracts. Prioritize a playable public transport vertical slice and preserve existing compatibility. Keep simulation independent of rendering and audio; introduce versioned extension interfaces through demonstrated transport use cases. Define reproducibility guarantees explicitly. Avoid premature abstraction and competing infrastructure.

The first proposed cross-cutting architecture topic is event dispatch and waiting, documented in OPTS_EVENT_SYSTEM_ARCHITECTURE.md. Subsequent work should reconcile companion documents with current code, identify gaps and dependencies, and produce focused ADRs and backlog items through existing review gates. No implementation or roadmap changes are authorized by this draft alone.
