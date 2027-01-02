---
id: OPTS-049
type: task
title: "Gamepad, wheel and driver's desk input"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: M-0035
epic: null
blocked_by: []
relates_to: []
commits: [a63a5730]
labels: []
created: 2026-11-22
updated: 2027-01-02
---

# OPTS-049: Gamepad, wheel and driver's desk input

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-049. Research item RG-08 in the [feature report](../../../audit/feature-research-omsi-lotus-2026-11-22.md), section 4 |
| **Severity** | minor |
| **Milestone** | [M-0035](../../../src/roadmap/phase-7/M-0035.md) for gamepad and wheel (owner decision 2026-11-22; [M-0142](../../../src/roadmap/phase-7/M-0142.md) status line now agrees); [M-0168](../../../src/roadmap/phase-18/M-0168.md) Driver's Desk Hardware Interface (proposed 2026-11-22) for the desk |
| **Status** | in progress: `a63a5730` (2026-12-29) put the analogue axes (`throttle`, `brake`, `steering`) in M-0035 per decision 0081 and proposed M-0168 for the desk interface. **Open:** (1) gamepad and wheel bindings are not built (board line "Gamepad and wheel rebinding", M-0035); (2) Done when point 1, that M-0142's status and out-of-scope section say the same about gamepad and wheel, is not confirmed; (3) the hardware wheel test (wheel axis codes, dead zone); (4) the `hidapi` licence review (C library, `build.rs` GPL header); (5) the owner's decision whether desk input goes through the registry or the control protocol. |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |

## Problem

OMSI 2 lists steering-wheel and joystick axis settings, with a wheel setup guide. LOTUS lists keyboard and controller settings and a plugin interface for a driver's desk.

OPTS state:

- Keyboard rebinding has a first slice. The registry has 26 built-in actions, and the key list is in `crates/opts-game/src/vehicle_keys.rs` and the help modules ([M-0142](../../../src/roadmap/phase-7/M-0142.md)).
- M-0142's status line says gamepad and wheel rebinding is still open. Its "Out of scope" section says the gamepad and steering wheel mapping needs [M-0035](../../../src/roadmap/phase-7/M-0035.md)'s device work. These two statements disagree and need one answer.
- The analogue axes for throttle and steering are not rebindable. M-0142 names them as M-0035's.
- There is no device plugin interface for a driver's desk. The control protocol ([ADR-0006](../../../src/adr/0006-control-protocol.md)) is for tooling and is not a device interface.

## Scope limit

Clean-room rule ([ADR-0002](../../../src/adr/0002-clean-room-policy.md)). Device support is specified from the public documentation of the input APIs and from OPTS's own tests. No OMSI or LOTUS input code or configuration files are used.

## Work

1. Resolve the M-0142 contradiction: either gamepad and wheel are in M-0142's scope, or they belong to M-0035 and the status line is corrected. Check that M-0035 owns the analogue axes.
2. Ask the owner whether a driver's desk interface is in scope at all. If it is out, record that. If it is in, it needs its own design note, and it should be decided together with OPTS-045 (TrackIR) because both are device interfaces.
3. If in scope, open a proposed milestone for the desk interface and link it here.

## Done when

- M-0142's status and its out-of-scope section say the same thing about gamepad and wheel.
- The desk interface has either a recorded decision (out of scope) or a proposed milestone.

## Research (2026-12-23)

Desk research note: [gamepad, wheel, desk and force feedback](../../../dev/research/iss045-049-input-devices-2026-12-23.md).

- Answered: gamepads come from gilrs 0.11.2 through bevy_gilrs 0.20.0. The candidate licences pass `deny.toml`. Rumble is two motors on Linux and Windows only (§3, §6).
- Answered: analogue pad axes for throttle, brake and steering already exist (`gamepad_input`). The "not rebindable" statement is stale (§5).
- Answered: script force feedback already reaches a device abstraction (`crates/opts-game/src/force_feedback.rs`), whose only device does nothing (§6).
- Open for the owner: whether desk input goes through the registry or the control protocol (§4.2, §8). The desk itself is in scope since 2026-11-22.
- Open for a wheel test: wheel axis codes on Linux and Windows, and the dead zone (§3.2, §8).
- Open for licence review: the hidapi C library and its `build.rs` GPL header (§4.3).

## Decision brief (2026-12-31)

### Q1. Does M-0142 or M-0035 own gamepad and wheel rebinding?

The two milestone pages contradict each other. Decision 0081 already answers it: M-0035 owns them.
- `docs/src/roadmap/phase-7/M-0142.md:30` ("Out of scope: gamepad and steering wheel mapping (needs M-0035's device work)").
- `docs/src/roadmap/phase-7/M-0035.md:20` and `:26` (M-0035 owns the rebinding, deliverable 1).
- `docs/decisions/0081-iss049-gamepad-wheel-in-m0035-desk-after-iss045.md` (exists; its decision text was not read in full).

Options:
- (a) M-0035 owns it; fix the status line and out-of-scope text of M-0142. Benefit: matches decision 0081 and M-0035. Cost: two docs edits. Risk: low.
- (b) Move gamepad and wheel into M-0142. Benefit: one milestone for all keys. Cost: M-0142 grows, and decision 0081 has to be reversed. Risk: reopens a settled decision.

Recommendation: (a). If the owner defers, the contradiction stays, and the ticket's "Done when" point 1 stays unmet.

Owner provides: a yes to (a). No other data needed.

### Q2. Is a driver's desk interface in scope, and does its input go through the registry or the control protocol?

The ticket says the desk has been in scope since 2026-11-22 (line 62, and the milestone note at line 25). Open: registry (the key and action registry of M-0142) or control protocol (ADR-0006).

Options:
- (a) Registry: desk input becomes actions like keys. Benefit: one path for every input; it reuses the rebinding work. Cost: the registry is a keyboard-first design and needs axis types (M-0142 already has analogue axes, line 27). Risk: a desk with many axes could clutter it.
- (b) Control protocol: desk is a tooling device. Benefit: keeps the game input simple. Cost: the protocol is for tooling (ticket line 38, ADR-0006), so a player's desk would depend on tooling. Risk: mixes two purposes.
- (c) Out of scope: record it and close M-0168. Benefit: no device work. Cost: a named feature is dropped. Risk: low, if the owner really does not want it.

Recommendation: (a), decided together with OPTS-045 (TrackIR), as the ticket asks (line 47). The desk milestone M-0168 stays "proposed" until then.

Owner provides: the choice, and confirmation that the desk is still wanted.

### Q3. The hidapi licence.

The hidapi C library and its `build.rs` GPL header are not reviewed (ticket line 26 item 4; research note section 4.3, `docs/dev/research/iss045-049-input-devices-2026-12-23.md`). Options: (a) accept hidapi after a licence review by the owner; (b) use a pure-Rust HID path, if one passes `deny.toml`; (c) no desk hardware yet. Recommendation: (c) until Q2 is decided, because no desk code exists (`crates/opts-game/src/force_feedback.rs` has a device that does nothing, per the ticket, line 61).

Owner provides: a licence decision. Legal review is outside this brief.

### Q4. Wheel hardware test.

The wheel axis codes on Linux and Windows and the dead zone are not known (ticket line 63). Owner provides: one wheel and a test run on each OS, with the axis values recorded. Until then the wheel binding stays unbuilt.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: M-0035 owns gamepad and wheel rebinding; correct the text of M-0142; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Desk input goes through the action registry, planned together with OPTS-045; M-0168 stays proposed; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Open on 2027-01-02, not decided. Recommendation: Add no `hidapi` dependency until its licence has been read; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q4.** Open on 2027-01-02, not decided. Recommendation: One wheel is tested on Linux and Windows and its axis values are recorded; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
