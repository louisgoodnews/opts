# OPTS network system architecture

Status: discussion draft, 2027-01-02. Owner-confirmed direction: shared extensible network system for transport, technical systems and urban infrastructure. Implementation details are proposals, not accepted ADRs.

## Shared contracts

Provide typed graph, node, edge and port contracts, stable identities, connectivity validation, topology changes and reachability operations where reuse is justified. Support directed and undirected networks, capacities, restrictions, temporal availability and spatial references as appropriate. Domain-specific topology, routing, electrical, hydraulic, pneumatic and other solvers retain their own physical and operational semantics. Do not require one universal graph storage format or solver.

## Cross-network dependencies

Represent explicit dependencies between transport, pedestrian, utility, vehicle technical and communication networks. Changes such as power loss may propagate through domain rules and canonical events, not hardcoded universal cascades. Define coupling, failure isolation, cycle handling and scheduler synchronization. Respect World Profiles and explicit map connectors; geographic proximity does not imply network connectivity.

## Authority and integration

Integrate spatial contracts, persistent entity identities, Type Registry, Service Registry, modules, scheduler and hybrid event sourcing. Each topology and dynamic state field has one canonical authority; derived indexes and caches are not competing state stores. Support Creator CLI and Anima discovery and authorized mutation, persistence and replay. Inventory existing traffic, routing, track, technical component and navigation implementations before selecting crate boundaries or abstractions. Prefer demonstrated reuse over premature generalization.

## Proposed validation

Test typed port compatibility, disconnected graphs, directed reachability, topology mutation, cache invalidation, cross-map connectors, utility-to-transport dependencies, deterministic event delivery, save/load and headless replay. Benchmark domain-specific graph workloads and compare existing implementations. No implementation or CI validation is claimed.
