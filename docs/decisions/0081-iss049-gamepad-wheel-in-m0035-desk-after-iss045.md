# 0081: OPTS-049: gamepad and wheel belong to M-0035; the driver's desk follows the OPTS-045 decision and uses the action registry

- **Status:** accepted
- **Date:** 2026-12-27
- **Decided by:** the decision agent, under the owner's delegation of 2026-12-27
- **Scope:** [OPTS-049](../planning/issues/tasks/OPTS-049-gamepad-wheel-and-desk-input.md); [M-0035](../src/roadmap/phase-7/M-0035.md) (gamepad and wheel); [M-0142](../src/roadmap/phase-7/M-0142.md) (status line); [M-0168](../src/roadmap/phase-18/M-0168.md) (driver's desk)

## Context
M-0142's status line said gamepad and wheel rebinding was open in that milestone. Its own Out of scope section and M-0035 both gave it to M-0035. The owner put the desk in scope on 2026-11-22 (M-0168, proposed). The desk research found that the analogue pad axes already exist, so the "not rebindable" statement is stale. The control protocol (ADR-0006) is for tooling and is not a device interface. The memo of 2026-12-27 recommends option A.

## Options
- **A.** Gamepad and wheel in M-0035. The desk waits until OPTS-045 is decided. Low cost.
- **B.** The desk goes through the registry of M-0142.
- **C.** The desk goes through the control protocol. Not chosen: ADR-0006 limits the protocol to tooling.

## Decision
- Gamepad and wheel rebinding belong to M-0035. The status line of M-0142 already says so (checked 2026-12-27: "the gamepad and wheel are M-0035's"), so no edit to M-0142 was needed.
- The analogue axes (throttle, brake, steering) belong to M-0035, as M-0142's scope already says.
- The driver's desk (M-0168) is in scope, as the owner decided. It starts after the TrackIR decision (OPTS-045, decision 0079), because the two are device interfaces and share one design. Its inputs go through the action registry of M-0142, not the control protocol.

## Consequences
- M-0142's status line and its Out of scope section agree (both give gamepad and wheel to M-0035).
- M-0035 should name the analogue axes in its deliverables. That edit is an open next step, not part of this change.
- The wheel axis codes and the dead zone need a wheel test (open). The hidapi licence and its `build.rs` header need a licence review (open).
- No device code is written here.
