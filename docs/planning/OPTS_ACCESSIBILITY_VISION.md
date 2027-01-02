# OPTS accessibility vision

Status: discussion draft, 2027-01-02. The owner confirmed accessibility for players and within the simulated world as foundational goals. Implementation details are proposals, not accepted ADRs.

## Player accessibility

Design accessible UI and input from the outset: scalable text and layouts, keyboard navigation, focus semantics, screen-reader integration where supported, contrast and non-color-only cues, captions and visual alternatives to audio cues, remappable inputs, alternative controllers, reduced motion and configurable camera effects. Apply consistent interaction design and cognitive accessibility principles. Accessibility preferences should be independent of scenario-start realistic versus simplified vehicle controls and should not require reducing simulation realism. Audit existing UI capabilities before choosing implementation mechanisms; do not claim universal assistive technology support.

## Accessibility within the simulated world

Anonymous schedule-driven NPCs may have extensible functional mobility requirements, including wheelchair access, reduced walking mobility, stroller access and other relevant journey constraints. Avoid personality or medical-diagnosis simulation. Model accessible entrances, paths, gradients, curbs, platforms, lifts, ramps, vehicle boarding interfaces and designated spaces through semantic content metadata and supported Anima behavior. Route across the complete accessible journey chain, accounting for equipment availability, capacity and regional/historical rules. A failed lift or ramp may invalidate a route and trigger rerouting or operational assistance. Preserve mobility constraints when switching simulation fidelity.

## Authoring and extensibility

Expose accessibility metadata through the native construction kit, Blender integration, authoring API and CLI protocol. Validate missing or inconsistent accessibility metadata, distinguish unknown accessibility from confirmed accessibility, and provide actionable diagnostics. Support community extensions and localization. Official content should demonstrate the same documented mechanisms.

## Proposed validation

Audit UI accessibility and existing passenger, routing and vehicle interfaces. Demonstrate keyboard-only UI navigation, scalable text, non-color-only signals and captioned announcements. Demonstrate a wheelchair-accessible journey with a lift outage, alternative routing and vehicle boarding. Test persistence and adaptive simulation fidelity. Include accessibility checks in content validation and regression tests where feasible. No implementation or CI validation is claimed.
