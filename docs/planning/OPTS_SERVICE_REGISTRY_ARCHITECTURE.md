# OPTS service registry architecture

Status: discussion draft, 2027-01-02. Owner-confirmed direction: shared service registry, explicit dependency injection and replaceable service implementations. Technical details are proposals, not accepted ADRs.

## Contracts and composition

Define versioned typed service interfaces for routing, weather, economy, timetables, localization, assets and other demonstrated needs. Declare required and optional dependencies explicitly. Resolve providers at a controlled composition boundary and inject typed handles; avoid unrestricted global service locator access. Preserve Rust static dispatch and efficient hot paths where appropriate. Expose authorized discovery through the shared type registry and machine-readable capability metadata.

## Provider selection and lifecycle

Propose application, world and session scopes, deterministic provider selection through explicit configuration, compatibility checks, dependency graph validation, cycle detection, initialization and shutdown ordering, error diagnostics and resource ownership. Reject ambiguous providers rather than silently selecting one. Support mod providers through appropriate sandboxed or trusted extension contracts. Do not promise arbitrary hot replacement; stateful replacement requires explicit migration and consistency guarantees. Record provider identities and versions in reproducibility manifests.

## Authority and integration

Services do not constitute a competing state authority or event bus. Mutating operations must respect the hybrid event sourcing architecture, ownership, permissions and simulation phases. Read-only queries may use typed interfaces directly. Distinguish service discovery from authorization. Review existing crate dependencies, Bevy resources, Anima host interfaces and native extension mechanisms before selecting implementation or crate boundaries.

## Proposed validation

Inject two compatible routing providers into a passenger-routing consumer without modifying that consumer. Test missing dependencies, cycles, ambiguous providers, version mismatch, world isolation, lifecycle cleanup, unauthorized calls, deterministic selection and headless replay. Benchmark overhead. No implementation or CI validation is claimed.
