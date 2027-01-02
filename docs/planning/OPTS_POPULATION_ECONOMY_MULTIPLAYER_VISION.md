# OPTS population, operator economy and multiplayer

Status: discussion draft, 2027-01-02. Complements the OPTS World and extensibility vision documents. Owner-confirmed product direction is separated from proposed implementation.

## Confirmed direction

- NPCs are anonymous, schedule-driven inhabitants, not named characters with individual life stories. Children travel to school and home; adults follow schedules involving workplaces, schools, universities, hospitals and other destinations.
- Simulate public transport operator economics in depth, initially without a complete city-wide macroeconomic simulation.
- Multiplayer is optional and player-hosted: players can host on their own machines and others can join. The project owner will not operate multiplayer servers. Singleplayer remains a primary use case.

## Proposed population model

Use extensible population categories, activity schedules, functional destinations, opening hours and capacities to derive origin/destination demand. Examples include pupils, workers, students, patients and visitors. NPCs need technical identifiers and sufficient journey state for consistent transfers, not names or personality systems. Support configurable daily and weekly patterns, mode choice and routing on actual connected networks. Missing map connections must not become traversable routes.

Use adaptive simulation fidelity: detailed nearby agents, simplified distant journeys and aggregate flows where appropriate. Preserve relevant activity, journey and passenger-count invariants when changing fidelity. Validate schedule feasibility and destination capacity. Building kits and native content metadata should expose functional entrances, capacities and destination categories; use Anima for supported custom behavior. Avoid assuming that these interfaces already exist.

## Proposed operator economy

Model revenue from fares, contracts and subsidies; expenses for wages, energy, maintenance, infrastructure, purchases and leasing; fleet availability, depreciation, financing, staffing, depots, timetable and duty planning, and optional tendering. Use explicit accounting rules, currencies, configurable jurisdiction-specific policies and extensible data models. Connect demand, service quality, operating costs and revenue to actual simulation events, avoiding duplicate accounting when regions change fidelity. Provide transparent diagnostics and reproducible economic scenarios.

Allow role-based, sandbox and career modes to configure financial constraints and progression without duplicating the underlying simulation. Detailed city macroeconomics, personal household finances and unrelated life-simulation mechanics are outside the initial scope. Operator ownership, competition, public-service obligations and specific progression rules remain open decisions.

## Proposed player-hosted multiplayer

Use a shared simulation core for offline singleplayer and optional multiplayer. A player-hosted authoritative simulation is the proposed baseline; clients submit actions and receive relevant state. Consider LAN discovery, direct IP/hostname connection and optional community-operated headless hosting. No mandatory first-party matchmaking, relay or server infrastructure. Document NAT/CGNAT and firewall limitations; do not promise universal direct Internet connectivity.

Validate package versions, world profiles, permissions and script capabilities before joining. Do not automatically execute untrusted downloaded code. Define role authorization, state replication, save ownership, disconnect behavior and time controls. Prepare architecture incrementally without making multiplayer a prerequisite for core singleplayer delivery.

## Proposed validation milestones

1. Inspect existing NPC, routing, timetable, scripting and simulation interfaces.
2. Demonstrate anonymous schedule-driven journeys between homes, schools and workplaces using real simulated transport.
3. Demonstrate a small operator with auditable revenue, costs, fleet and service-quality feedback.
4. Verify persistence and adaptive fidelity across connected and disconnected world regions.
5. Demonstrate optional local player hosting with a second client and matching content versions, after core singleplayer functionality is stable.

These are discussion proposals, not scheduled roadmap commitments or claims of existing implementation.
