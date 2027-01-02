# OPTS replay and analytics vision

Status: discussion draft, 2027-01-02. Owner-confirmed direction: native replay, statistics, analysis, data export and alternative simulation branches. OPTS Analytics is a proposed working name. Technical details are proposals, not accepted ADRs.

## Replay and branching

Support reviewing recorded simulation runs from available camera perspectives, inspecting operational events and restoring checkpoints to explore alternative outcomes without overwriting the original run. Distinguish visual playback from authoritative state restoration. Propose versioned checkpoints, recorded external inputs, seeded random streams, content version manifests and explicit simulation-time ordering. Document determinism limits across platforms, versions and extensions; do not promise bitwise reproducibility without verification. Preserve relevant state across adaptive fidelity and connected maps.

## Statistics and analysis

Expose operational metrics including punctuality, passenger demand, occupancy, missed connections, accessibility, traffic flow, energy and operator economics. Define metric semantics, units, aggregation windows and missing-data handling. Allow mod-defined metrics through documented extension contracts and supported Anima interfaces. Provide CSV and JSON exports, dashboards and event inspection. Keep anonymous population data anonymous and avoid unnecessary personal telemetry.

## Integration

Make analysis available to players, content creators and authorized agents through the authoring CLI and proposed runtime integration protocol where appropriate. Support offline operation and optional headless scenario evaluation. Provide configurable recording scope, retention and storage budgets. Respect multiplayer host authority and permissions. Review existing replay, telemetry, persistence and scripting architecture before introducing new abstractions.

## Proposed validation

Record and replay a bus service with a disruption; restore a checkpoint and compare alternative dispatch responses. Verify metric definitions against known events, export consistency, original-run preservation and content-version mismatch diagnostics. Test recording overhead, bounded storage and reproducibility within documented limits. No implementation or CI validation is claimed.
