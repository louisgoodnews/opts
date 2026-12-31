---
id: ISS-045
type: gap
title: "TrackIR head tracking has no owner decision"
status: done
resolution: completed
priority: low
severity: minor
milestone: M-0166
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-11-22
updated: 2026-12-29
---

# ISS-045: TrackIR head tracking has no owner decision

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-045. Research item RG-04 in the [feature report](../../../audit/feature-research-omsi-lotus-2026-11-22.md), section 4 |
| **Severity** | minor |
| **Milestone** | [M-0166](../../../src/roadmap/phase-18/M-0166.md) TrackIR Head Tracking (proposed 2026-11-22) |
| **Status** | done (in working tree 2026-12-29, pending commit): `OpentrackUdpSource` (`127.0.0.1:4242`, 48-byte `decode_opentrack_packet`), loopback tests, and `open_default_source` wiring (with no-op fallback on bind error) complete per decision 0079; opentrack licence confirmation remains an owner legal note. |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |

## Problem

OMSI 2 lists TrackIR 5 support as a verified base feature. The store page is the source, so the claim is "stated by the publisher", not "checked in game".

OPTS has no head-tracking code or documentation. A search of `crates/`, `docs/src/` and `docs/audit/` for TrackIR and head tracking finds hits only in the research report itself. The 2026-11-18 parity matrix places it under "out of scope?" with no owner decision. The gap affects only players who own the hardware.

## Scope limit

Clean-room rule ([ADR-0002](../../../src/adr/0002-clean-room-policy.md)). Nothing from OMSI is used to design the feature. The hardware interface would be specified from the vendor's public documentation, if the decision is yes.

## Work

1. Put the question to the owner: in scope or out of scope.
2. If out of scope, record it in the parity matrix row and in the feature register, with the reason.
3. If in scope, a device interface is needed. It should be designed together with the input-device decision in ISS-049 (RG-08). Then open a proposed milestone.

## Done when

- The owner's yes or no is recorded in the parity matrix row for TrackIR.
- If yes, a proposed milestone exists in the roadmap and ISS-049 is linked to it.

## Research (2026-12-23)

Desk research note: [TrackIR, opentrack UDP and head-tracking state](../../../dev/research/iss045-049-input-devices-2026-12-23.md).

- Answered: the only route covering Linux, Windows and macOS on the OPTS side is a UDP receiver fed by opentrack (§2.3). The TrackIR SDK is Windows-only in practice (§2.1).
- Answered: the head-tracking code already exists (`crates/opts-bevy/src/head_track/`, cockpit camera, settings `controls.head_tracking`). The backend is a no-op, so no pose ever arrives (§9).
- Open for the owner: whether a native TrackIR backend is wanted besides the UDP receiver (the feature itself is in scope since 2026-11-22). The SDK terms were not retrieved (§8).
- Open for the researcher: the opentrack UDP packet layout. It is only a snippet, not confirmed (§2.2).
- Open for licence review: opentrack's licence. Its README says ISC; the licence files were not read (§2.2).
