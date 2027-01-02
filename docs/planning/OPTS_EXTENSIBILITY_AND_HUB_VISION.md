# OPTS extensibility, modular authoring and Hub

Status: discussion draft, 2027-01-02. Complements OPTS_WORLD_AND_CONTENT_AUTHORING_VISION.md. Product direction confirmed by the owner; implementation details below are proposals, not accepted ADRs.

## Confirmed direction

Everything in OPTS should be extensible by design. OPTS ships a native construction kit of reusable parts for buildings, streets and other simulation content, supports Blender natively, and provides an integrated mod platform independent of Steam Workshop based on an open protocol. These capabilities serve immersive public transport simulation, not general-purpose game development.

## Modular authoring

Provide reusable semantic components, assemblies and parameterized templates for buildings, roads, rail, infrastructure and vehicles. Community authors can extend the supplied catalog with their own components and assemblies. Components carry geometry, materials, dimensions, typed connection points and simulation semantics. Assemblies can themselves become reusable components; validate references and prevent dependency cycles.

Proposed native tools include primitives, splines and extrusion for simple geometry. Integrate Blender for custom geometry, materials, animation, collision and LOD authoring through a documented native content workflow and an official integration where feasible. Inspect existing Blender SDK plans before choosing formats or implementing an add-on. Human editors and AI agents should share the same authoring API and versioned CLI protocol. Anima supplies supported functional behavior.

## Extensibility contracts

Official and community content should use the same documented extension mechanisms wherever feasible. Cover maps, assets, behavior libraries, simulation systems, UI, roles, game modes, tools and CLI capabilities. Distinguish data-only packages, sandboxed behavior, system extensions and explicitly trusted native code. Extensibility does not imply unrestricted access to engine internals or bypassing safety invariants.

Use stable identifiers, versioned schemas, declared capabilities, dependency constraints, migrations and compatibility tests. Review existing Rust crate boundaries and scripting interfaces before specifying plugin ABI or runtime mechanisms.

## OPTS Hub

Propose an integrated browser and package manager for maps, vehicles, buildings, kits, Anima libraries, tools, extensions and World Profiles. Support discovery, installation, updates, dependency resolution, compatibility checks, version pinning, rollback and local/offline use.

The open repository protocol should allow independently hosted repositories and a first-party index if desired. No mandatory Steam account or single central hosting provider. Specify machine-readable manifests, immutable package versions, hashes, publisher identity, repository trust configuration and reproducible dependency lockfiles. Treat downloaded executable behavior as untrusted; request explicit approval for elevated capabilities. Validate archive paths, size limits and licenses. Separate package installation from activation in a profile.

World Profiles should reference exact map/package versions and connections, resolve geographic conflicts, and remain shareable without bundling assets that cannot legally be redistributed. Missing map connections remain disconnected; the Hub must not invent geographical content.

AI agents may discover, author, validate and package content through the CLI; publishing requires explicit authorization. Preserve provenance and existing clean-room OMSI compatibility boundaries.

## Proposed delivery order

1. Audit existing native package, profile, editor, Blender and scripting implementations.
2. Demonstrate a reusable building kit component and assembly, created through both editor and CLI, with supported Anima behavior.
3. Demonstrate Blender round-trip or documented import/export with semantic metadata preserved.
4. Define package manifests, dependency resolution and local repository installation.
5. Demonstrate two independently hosted repositories, compatible updates, rollback and profile activation.
6. Add integrated discovery and publishing workflows after trust, moderation and licensing policies are agreed.

## Open decisions

Repository federation versus independent indexes; first-party hosting and moderation; identity and signing; native extension isolation; Blender integration details; compatibility and migration guarantees; package naming and version policy. The name OPTS Hub is provisional. No hosting or implementation commitments are made here.
