# OPTS module and plugin architecture

Status: discussion draft, 2027-01-02. Owner-confirmed direction: unified module and plugin system in which native functional areas and community extensions follow the same public extension contracts where applicable. Technical details are proposals, not accepted ADRs.

## Module contracts

Declare namespaced identity, version, dependencies, provided and required services, public types, published and subscribed events, capabilities, permissions, lifecycle hooks, persistence and compatibility requirements. Integrate with the shared Type Registry, Service Registry, Event Dispatcher and hybrid event sourcing. Avoid competing authorities and unrestricted global access.

## Extension tiers and trust

Support built-in native modules, trusted compiled plugins, sandboxed Anima modules and declarative content modules. Shared contracts do not imply identical privileges or arbitrary runtime replacement. Native in-process code is not inherently sandboxed; require explicit trust or evaluate isolation. Deny unauthorized filesystem, network and authoritative state access for sandboxed extensions. Evaluate stable ABI, process isolation and versioned protocol options before selecting native plugin technology. Do not assume Rust ABI stability.

## Lifecycle and composition

Propose manifest validation, dependency graph resolution, deterministic provider selection, initialization, activation, shutdown and resource cleanup. Detect cycles, incompatible versions and namespace conflicts. Define state migration, failure handling and safe unload constraints. Record exact module versions and configuration in world profiles and reproducibility manifests. Integrate package discovery and dependency resolution with OPTS Hub without mandatory central infrastructure. Preserve existing crate boundaries and clean-room compatibility; inventory current architecture before introducing new abstractions.

## Proposed validation

Demonstrate built-in and community routing providers using the same public service contract; register a mod-defined type and event; test dependency cycles, incompatible versions, permissions, failed initialization, subscription cleanup, persistence and headless replay. Measure overhead and document trust boundaries. No implementation or CI validation is claimed.
