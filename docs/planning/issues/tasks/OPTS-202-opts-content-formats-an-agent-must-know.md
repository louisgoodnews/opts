---
id: OPTS-202
type: task
title: "Research: OPTS content formats an agent must know"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0201
epic: null
blocked_by: []
relates_to: [OPTS-206]
commits: [25fbe96a]
labels: []
created: 2026-12-25
updated: 2027-01-01
---

# OPTS-202: Research: OPTS content formats an agent must know

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Status** | done: report [202-opts-content-formats.md](../../../dev/research/blender-toolkit/202-opts-content-formats.md); gaps filed as OPTS-339 to OPTS-354; combined in the OPTS-206 strategy. |
| **Area** | agent tooling, Blender, content authoring (no code yet) |
| **Kind** | research |

## Summary

Decide what an agent must know about each content type (scenery objects, vehicles, interiors, the `.o3d` and `.sco` formats) to produce valid content, and what the SDK must say about each. Use the docs in `docs/src/formats/` and the reader code only.

## Acceptance criteria

- [x] A report lists per content type the facts an agent needs, with a pointer to the doc or code.
- [x] Gaps in the docs are named as issues, not guessed.
- [x] Clean-room constraints are stated for each format.

## Gap tickets

One ticket per gap in R-202 section 2 (G1 to G16), all in backlog with priority low, epic OPTS-200:

- G1 frame labels: [OPTS-339](OPTS-339-frame-labels-disagree-between-the-o3d-vehicle-and-animation.md)
- G2 face winding rule: [OPTS-340](OPTS-340-face-winding-rule-conflicts-o3d-says-counter-clockwise-in.md)
- G3 box conventions: [OPTS-341](OPTS-341-box-conventions-conflict-scenery-boxes-are-half-extents-vehicle.md)
- G4 matrix chunk export: [OPTS-342](OPTS-342-matrix-chunk-export-is-undefined-the-docs-say-opts.md)
- G5 bone-weight rules (Q-010): [OPTS-343](OPTS-343-bone-weight-rules-are-open-bone-names-against-model.md)
- G6 validator rejects for meshes: [OPTS-344](OPTS-344-validator-rules-are-not-defined-the-reader-salvages-damaged.md)
- G7 face material index range: [OPTS-345](OPTS-345-face-material-indices-have-no-range-check-in-the.md)
- G8 header stamp semantics: [OPTS-346](OPTS-346-header-stamp-semantics-conflict-the-o3d-page-calls-it.md)
- G9 keyed-file decision (owner): [OPTS-347](OPTS-347-the-decision-on-keyed-protected-o3d-files-is-not.md)
- G10 `.sco` unknown-keyword warning: [OPTS-348](OPTS-348-the-sco-page-says-unknown-keywords-produce-a-warning.md)
- G11 texture rules (Q-TX04, Q-TX05, Q-TX07): [OPTS-349](OPTS-349-texture-rules-are-open-non-power-of-two-and.md)
- G12 interior-light second value name: [OPTS-350](OPTS-350-the-interior-light-second-value-has-three-names-range.md)
- G13 interior page: [OPTS-351](OPTS-351-there-is-no-interior-page-interior-facts-are-spread.md)
- G14 validators spec only, no mesh or texture check kind: [OPTS-352](OPTS-352-validators-are-a-specification-only-opts-edit-has-no.md)
- G15 mesh paths under neither folder: [OPTS-353](OPTS-353-no-export-rule-for-mesh-paths-that-resolve-under.md)
- G16 last-updated dates in sco and o3d pages: [OPTS-354](OPTS-354-last-updated-dates-in-the-sco-and-o3d-pages.md)

## Research (2026-12-25)

Report: [R-202](../../../dev/research/blender-toolkit/202-opts-content-formats.md).

## Clean-room note

Findings about OMSI content come from the docs in `docs/src/formats/`, the reader code, and the project's own corpus notes only. No OMSI binary, string dump or asset is used (ADR-0002).

## Verification

- 2027-01-01: NOT verified (earlier entry, superseded). The gap criterion was open because no ticket existed for the 16 gaps of R-202 section 2.
- 2027-01-01: verified. Report R-202 gives facts per content type (section 1, with pointers), the 16 gaps (section 2) and clean-room constraints per format (section 3). The 16 gaps are filed as OPTS-339 to OPTS-354 (listed above). The report's other criteria are met by sections 1 and 3, so the ticket is done (resolution completed).
