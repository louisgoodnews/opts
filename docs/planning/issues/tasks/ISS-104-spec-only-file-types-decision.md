---
id: ISS-104
type: task
title: "Decide the status of the spec-only file types (.rdy, .rra, .ocu, .amf, .oop, .olf)"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: [ISS-110, ISS-115]
commits: []
labels: []
created: 2026-11-27
updated: 2026-12-25
---

# ISS-104: Decide the status of the spec-only file types (.rdy, .rra, .ocu, .amf, .oop, .olf)

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-104 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (documentation accuracy; `.rdy` is large) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | in progress: owner decision 2026-12-21: keep the .rdy cache; readers exist for all six types (ISS-110 to ISS-115); spec status stays draft and the done-when items are not all checked ([research note](../../../dev/research/iss104-2026-12-24.md)) |

## Problem

`docs/src/formats/text/misc-types.md` describes six types that have no reader in the code (report 02, Coverage matrix and Code-vs-spec row 7; report 01, Extension census):

| Type | Files (census 2026-11-27) | Spec claim | Code |
| :--- | ---: | :--- | :--- |
| `.rdy` | 8,198 (1.7 GiB) | Cached terrain mesh in `.o3d` format | No reader |
| `.rra` | 74 | Coverage claimed (✅ in the page) | No reader |
| `.ocu` | 9 | Vehicle-use rules | No reader |
| `.amf` | 43 | Add-on manifest, not needed at run time | No reader |
| `.oop` | 75 | Option preset, not needed for rendering | `opts-catalogue` classifies by extension only |
| `.olf` | 42 | Language string table | `opts-catalogue` classifies by extension only |

The census and the 2026-10-04 inventory differ for some of these (`.rdy` 5,590 and `.rra` 36 in the inventory; see ISS-107). Report 02 raises an open question: whether the `.rdy` cache is needed at all, given that the spec says OPTS can rebuild it from `.map.terrain`.

## Goal

Each type has a status that matches the code, and a recorded decision on whether OPTS needs it.

## Next

1. For each type, set the status line in `misc-types.md` to "no reader in code (dated)". Remove a ✅ where there is no reader.
2. For `.rdy`, the project lead decides: OPTS does not need the cache (rebuild from `.map.terrain`), or it needs a reader. Record the decision in the page and in the ISS.
3. For `.olf`, `.oop` and `.amf`, check the catalogue use and decide between a spec page, or a ⚪ "not used in code" entry in the glossary.
4. Consider giving `.rdy` and `.rra` their own pages, if the decision in step 2 needs more than one section.

## Done when

- Each of the six types has a status line that matches the code (a reviewer checks with a grep for a reader). Met 2026-12-31: status paragraphs or rows in `misc-types.md` for `.rdy`, `.rra`, `.ocu`, `.amf`, `.oop` and `.olf` name the reader crate, its ISS and commit, and the grep result for consumers (no crate other than the reader imports any of the six). The "no reader" wording of Next 1 is stale: all six readers are merged (ISS-110 to ISS-115).
- The `.rdy` decision is recorded with the name of the deciding role and the date. Met 2026-12-31: the `.rdy` section of `misc-types.md` records "keep the cache", dated 2026-12-21, deciding role "owner" (the ticket's own word; it names no person).
- No page claims a module that does not exist (cross-check with ISS-103). Met 2026-12-31: a scan of all 107 Parser Crate/Module rows in `docs/src/formats` flags only the historical `osc.md` note and a wildcard in prose (see [the recheck report](../../../knowledge/reports/2026-12-31-format-mismatch-recheck.md)). The crate graph (`docs/src/architecture/crate-graph.md`) has no "no reader" or placeholder wording left for these types, and `python3 scripts/crate_graph.py --check` gives 0 differences, so it was not edited.
- The ✅ mark for `.rra` is removed or justified in the page. Met 2026-12-31: `misc-types.md` has no ✅ on any `.rra` row or section, and the `.rra` section now says why no mark is used. Open: `docs/src/formats/inventory.md:86` still shows ✅ for `.rra` (the inventory page, not `misc-types.md`; not edited here).

## Research (2026-12-24)

[Research note](../../../dev/research/iss104-2026-12-24.md). All six types have reader crates on this branch, so the 'no reader' premise is stale, and no game crate uses them. Still open: record the `.rdy` decision in `misc-types.md` and fix the stale crate-graph placeholders.
