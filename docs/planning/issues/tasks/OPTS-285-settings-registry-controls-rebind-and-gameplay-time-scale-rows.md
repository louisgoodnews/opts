---
id: OPTS-285
type: task
title: "Settings registry: controls.rebind and gameplay.time_scale rows"
status: in-progress
resolution: null
priority: medium
severity: null
milestone: M-0063
epic: null
blocked_by: []
relates_to: [OPTS-049]
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-285: Settings registry: controls.rebind and gameplay.time_scale rows
## Description

The last "not available yet" rows of the settings registry. Audio (M-0027), view distance (M-0029) and keyboard bindings (M-0142) are real since 2026-10-20.

On 2026-12-31 the missing l10n keys for `set-bk-tempomat` and `set-bk-lane_assist` were added and `docs/src/reference/settings.md` was regenerated.

Open: `controls.rebind` (gamepad and wheel, M-0035; see OPTS-049) and `gameplay.time_scale`.

## Done when

- [ ] The `controls.rebind` row is real, for gamepad and wheel bindings (M-0035; see OPTS-049).
- [ ] The `gameplay.time_scale` row is real.
- [ ] `docs/src/reference/settings.md` is regenerated after the change, and the settings registry tests pass.

## Decision brief (2026-12-31)

**Question 1.** Where does gamepad and wheel rebinding (`controls.rebind`) belong: M-0142 or M-0035? The two milestone pages contradict each other.

**Options**
1. *Move it to M-0035 and correct the M-0142 status line.* Benefit: matches the owner decision of 2026-11-22 recorded in OPTS-049. Cost: one docs edit. Risk: low.
2. *Put gamepad and wheel into M-0142's scope.* Benefit: rebinding lives in one place. Cost: M-0142 grows; the device work it names as M-0035's is duplicated. Risk: scope creep.
3. *Leave the row as "not available yet" until the hardware work is done.* Benefit: honest. Cost: the registry keeps an open row. Risk: none beyond the open row.

**Evidence**
- `docs/planning/issues/gaps/OPTS-049-gamepad-wheel-and-desk-input.md:25`: owner decision of 2026-11-22 places gamepad and wheel in M-0035.
- `OPTS-049` lines 36-37 and 46: M-0142's status and out-of-scope section disagree with each other; the analogue axes are not rebindable.
- `docs/src/reference/settings.md:227`: `gameplay.time_scale` row reads "not available yet (M-0064)".

**Recommendation: option 1.** It matches the recorded owner decision. The edit is to M-0142's status line only.

**Question 2.** Should `gameplay.time_scale` become a real setting?
**Options:** (a) implement the row on top of the existing `sim.time_scale` control method (`docs/src/reference/control-protocol.md:295`), range 0 to 60, default 1; (b) remove the row from the registry; (c) leave it as is.
**Recommendation: (a)**, with a cap and a note on physics stability. Stability at high scales is **unverified**; a test must show the vehicle model does not diverge at, for example, 60x. Note that `settings.md:227` ties the row to M-0064, which is the HUD milestone; that link looks wrong and should be corrected with (a).

**Question 3 (blocks the gamepad part).** Is `hidapi` allowed? OPTS-049 line 26 names a licence review (a C library with a GPL header in `build.rs`) and a hardware wheel test (axis codes, dead zone). **Recommendation:** no dependency is added until the licence review is written down.

**If the owner defers:** the two rows stay "not available yet"; the registry is otherwise complete (38/38 tests, per `M-0063.md:7`).

**What the owner provides:** the option for Q1; a yes/no on `time_scale` as a user setting; a decision on `hidapi`; a physical wheel or gamepad for the hardware test.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: M-0035, as OPTS-049 Q1; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: `gameplay.time_scale` becomes a real setting, 0 to 60, default 1, with a stability test at 60; correct the M-0064 link; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Open on 2027-01-02, not decided. Recommendation: As OPTS-049 Q3; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
