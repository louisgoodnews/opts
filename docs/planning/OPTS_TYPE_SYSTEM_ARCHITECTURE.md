# OPTS shared type system architecture

Status: discussion draft, 2027-01-02. Owner-confirmed direction: a shared, extensible, runtime-introspectable type system. OPTS Type Registry is a proposed working name. Implementation details are proposals, not accepted ADRs.

## Canonical contracts

Provide one canonical public schema contract per type and version across Rust, Anima, Creator CLI, Connect, Hub and Analytics. Cover events, commands, queries, entity identifiers, component and asset schemas, physical quantities, typed technical ports and extension-defined types. Preserve native Rust compile-time safety and efficient numerical representations; runtime introspection must not require dynamic dispatch or serialization in every hot path. Reuse existing type and unit definitions where possible.

## Registration and introspection

Propose stable namespaced identifiers, schema versions, field metadata, units and dimensions, constraints, documentation and capability discovery. Support mod-defined schemas with collision detection, dependency validation, scoped registration and lifecycle management. Define compatibility and migration rules for saved state, durable events, scripts and external clients. Generate bindings or descriptors from canonical definitions where feasible rather than manually duplicating contracts. Expose machine-readable discovery to authorized agents without granting mutation permissions.

## Integration and validation

Integrate with the owner-confirmed hybrid event sourcing architecture. Inventory existing Rust model types, script language, VBL/Anima units, serialization and Bevy reflection before selecting crate boundaries or schema technology. Distinguish public schemas from private implementation types and registry metadata from authoritative simulation state. Demonstrate one typed vehicle event discoverable in Rust, Anima and CLI; reject incompatible units and namespace collisions; test schema evolution, mod lifecycle, persistence and headless execution. Benchmark registration and hot-path overhead. No implementation or CI validation is claimed.
