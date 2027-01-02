# OPTS spatial system architecture

Status: discussion draft, 2027-01-02. Owner-confirmed direction: shared extensible spatial system as the platform-wide spatial foundation. Implementation details are proposals, not accepted ADRs.

## Spatial contracts

Define consistent global and local reference frames, coordinate transformations, units, precision and spatial relationships. Support real and fictional planet/map georeferencing, nested moving frames for vehicles and interiors, spatial queries, portals, streaming and adaptive fidelity. Evaluate geodetic versus Cartesian representations, datum handling, floating origins and numerical error budgets before selecting formats. Planet, region, map, tile and entity frames are illustrative, not mandatory storage hierarchy.

## World composition

Respect World Profiles for overlapping map alternatives. Only explicit compatible connectors establish traversable connections; disconnected maps require explicit teleportation, not generated gap fillers. Separate geographic proximity from network reachability. Preserve stable entity identities and authoritative state through map boundaries, streaming and frame changes. Support standalone maps and existing OMSI compatibility without requiring georeferencing for every asset.

## Integration

Traffic, physics, navigation, acoustics, weather, rendering, utilities and analytics share spatial contracts but may use specialized indexes and solvers. Avoid competing position authorities; derived indexes and rendering transforms are not canonical state. Integrate with entity-component architecture, scheduler, hybrid event sourcing, type registry and module permissions. Record frame and map versions for persistence and replay. Inventory existing map coordinates, tile streaming, physics and navigation implementations before selecting crate boundaries or migration.

## Proposed validation

Test coordinate round trips and precision, moving vehicle interiors, explicit cross-map connectors, overlapping profile alternatives, disconnected maps, streaming restoration, spatial index consistency and headless replay. Benchmark large-world queries and memory. No implementation or CI validation is claimed.
