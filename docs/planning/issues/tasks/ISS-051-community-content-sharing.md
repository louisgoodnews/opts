---
id: ISS-051
type: task
title: "Sharing and distribution of community content"
status: backlog
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-11-22
updated: 2026-12-27
---

# ISS-051: Sharing and distribution of community content

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-051. Research item RG-10 in the [feature report](../../../audit/feature-research-omsi-lotus-2026-11-22.md), section 4 |
| **Severity** | minor |
| **Milestone** | [Phase 6](../../../src/roadmap/phase-6/README.md) Modding Ecosystem; depends on [M-0051](../../../src/roadmap/phase-6/M-0051.md) Editor Mode (E1 to E6 open, not started). Scheduled after the editor, per the owner 2026-11-26. |
| **Status** | decided 2026-12-27 by the agent (decision 0082): first version is manual file sharing plus a static git index; nothing hosted; mod.io and Workshop deferred. Open: M-0031 page is not in the repository; Workshop answer; hosting is an owner question. |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |

## Problem

OPTS plans a modding ecosystem in Phase 6. The phase is planned but not started, and its first item (M-0031, modding architecture and packaging) is planned ([phase 6](../../../src/roadmap/phase-6/README.md)). The vision says modders publish vehicles, maps and scenarios ([vision](../../../src/vision.md), line 137).

The gap is the sharing and distribution layer, not the content formats. OMSI 2 has an add-on and mod ecosystem, and its Steam Workshop support is unverified. LOTUS lists a Steam Workshop for extra content and a level editor for sharing. Neither is used as a design source.

## Scope limit

Clean-room rule ([ADR-0002](../../../src/adr/0002-clean-room-policy.md)). Packaging and distribution are specified for OPTS's own package format. No OMSI or LOTUS package, Workshop metadata or upload format is copied.

## Work

1. When Phase 6 is picked up, add a sharing and distribution section to the M-0031 scope. It should answer: where packages are hosted, how they are found, how they are verified, and whether a first version has any hosted sharing at all.
2. Record the first-version decision: manual file sharing only, or a hosted channel. A hosted channel needs a separate owner decision because it adds an external service.
3. Keep the Workshop question open until a source for OMSI's Workshop support is verified.

## Done when

- The M-0031 scope has a sharing and distribution section, and the first-version decision is recorded in the Phase 6 page.

## Research (2026-12-23)

Desk research note: [iss051-100-106 community facts](../../../dev/research/iss051-100-106-community-facts-2026-12-23.md).

- Answered: a first-version sharing option comparison (manual files, git or static index, mod.io, Steam Workshop) with cost, account, licence, moderation, integrity and offline criteria. Proposed: manual files plus a static git index for the first version, with mod.io and Workshop deferred (section 6 of the note).
- Answered in part: no Steam Workshop for OMSI 2 was found (medium-low confidence; store page and SteamDB did not load). Community sharing is by manual copy and fan sites (snippets).
- Still open for the owner: whether to host anything at all in a first version, and the ADR-0002 risk of repackaged OMSI assets (mitigations listed, not decided).
- Still open: the Steam store and Workshop tab, to confirm the Workshop answer.
