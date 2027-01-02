---
id: OPTS-104
type: task
title: "Decide the status of the spec-only file types (.rdy, .rra, .ocu, .amf, .oop, .olf)"
status: done
resolution: completed
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: [OPTS-110, OPTS-115]
commits: [22672f1c]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-104: Decide the status of the spec-only file types (.rdy, .rra, .ocu, .amf, .oop, .olf)

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-104 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (documentation accuracy; `.rdy` is large) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | done: status lines, `.rdy` decision and the inventory mark are in place (`22672f1c`) |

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

The census and the 2026-10-04 inventory differ for some of these (`.rdy` 5,590 and `.rra` 36 in the inventory; see OPTS-107). Report 02 raises an open question: whether the `.rdy` cache is needed at all, given that the spec says OPTS can rebuild it from `.map.terrain`.

## Goal

Each type has a status that matches the code, and a recorded decision on whether OPTS needs it.

## Next

1. For each type, set the status line in `misc-types.md` to "no reader in code (dated)". Remove a ✅ where there is no reader.
2. For `.rdy`, the project lead decides: OPTS does not need the cache (rebuild from `.map.terrain`), or it needs a reader. Record the decision in the page and in the ISS.
3. For `.olf`, `.oop` and `.amf`, check the catalogue use and decide between a spec page, or a ⚪ "not used in code" entry in the glossary.
4. Consider giving `.rdy` and `.rra` their own pages, if the decision in step 2 needs more than one section.

## Done when

- Each of the six types has a status line that matches the code (a reviewer checks with a grep for a reader). Met 2026-12-31: status paragraphs or rows in `misc-types.md` for `.rdy`, `.rra`, `.ocu`, `.amf`, `.oop` and `.olf` name the reader crate, its ISS and commit, and the grep result for consumers (no crate other than the reader imports any of the six). The "no reader" wording of Next 1 is stale: all six readers are merged (OPTS-110 to OPTS-115).
- The `.rdy` decision is recorded with the name of the deciding role and the date. Met 2026-12-31: the `.rdy` section of `misc-types.md` records "keep the cache", dated 2026-12-21, deciding role "owner" (the ticket's own word; it names no person).
- No page claims a module that does not exist (cross-check with OPTS-103). Met 2026-12-31: a scan of all 107 Parser Crate/Module rows in `docs/src/formats` flags only the historical `osc.md` note and a wildcard in prose (see [the recheck report](../../../knowledge/reports/2026-12-31-format-mismatch-recheck.md)). The crate graph (`docs/src/architecture/crate-graph.md`) has no "no reader" or placeholder wording left for these types, and `python3 scripts/crate_graph.py --check` gives 0 differences, so it was not edited.
- The ✅ mark for `.rra` is removed or justified in the page. Met 2026-12-31: `misc-types.md` has no ✅ on any `.rra` row or section, and the `.rra` section now says why no mark is used. Open: `docs/src/formats/inventory.md:86` still shows ✅ for `.rra` (the inventory page, not `misc-types.md`; not edited here).

## Research (2026-12-24)

[Research note](../../../dev/research/iss104-2026-12-24.md). All six types have reader crates on this branch, so the 'no reader' premise is stale, and no game crate uses them. Still open: record the `.rdy` decision in `misc-types.md` and fix the stale crate-graph placeholders.

## Decision brief (2026-12-31)

### Q1. The `.rdy` decision (keep the cache or not): already decided.

The owner decision of 2026-12-21 is to keep the `.rdy` cache, and `misc-types.md` records it (ticket line 57, verified in the ticket; the page itself not opened here). Remaining for the owner: nothing on `.rdy`. Decision 2026-12-21 stands. If the owner wants it reopened, the trade-off is: the install holds about 1.7 GiB of `.rdy` files (census, ticket line 34), so keeping the cache means keeping that reader (OPTS-110) and its disk use in the design, while dropping it means rebuilding from `.map.terrain` at load time (report 02; the rebuild cost is unverified).

### Q2. Do `.oop` and `.olf` need a game consumer?

Readers now exist for all six types (OPTS-110 to OPTS-115 exist as files: `docs/planning/issues/tasks/OPTS-110-reader-rdy.md` to `OPTS-115-reader-olf.md`, verified by listing). The research says no game crate uses them (`docs/dev/research/iss104-2026-12-24.md`). Options: (a) keep them as tooling readers, documented as "not used by the game" (benefit: no loss; cost: maintenance of unused readers); (b) remove the readers and keep the spec as "not used" (benefit: less code; cost: the spec loses its reader). Recommendation: (a), since the readers exist and are tested.

Owner provides: the choice.

### Q3. Close OPTS-104?

Most Done-when items are met on 2026-12-31 (ticket lines 56-59). Open: the `.rra` mark in `docs/src/formats/inventory.md:86` (ticket line 59), and the crate-graph placeholders (the research says they are stale). Owner decides whether to close once the inventory line is fixed.

If the owner defers: the ticket stays in progress, and the inventory row stays wrong.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Keep the `.rdy` cache; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Decision 2027-01-02: `.oop` and `.olf` stay tooling readers, documented as not used by the game; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q3.** Decision 2027-01-02: Close only after the `.rra` mark in the inventory is fixed (OPTS-103 Q3); see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Completion (2027-01-02)

2027-01-02 swarm b04: done.

- [x] Each of the six types has a status line in `misc-types.md`; a grep over `crates/*/src` and manifests finds no consumer of the six reader crates (one mention in `opts-omsi-ocu/src/lib.rs` names `opts-omsi-oop`).
- [x] `.rdy`: keep the cache, owner, 2026-12-21.
- [x] `python3 scripts/crate_graph.py --check`: 0 differences.
- [x] The `✅` for `.rra` is gone from `inventory.md` (`22672f1c`).
- `.oop` and `.olf` are documented as not used by the game (decision 0095, Q2).
