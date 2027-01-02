---
id: OPTS-226
type: task
title: "Editor MVP: L2 editing buffer and opts-gui view with the eight features of strategy section 3"
status: blocked
resolution: null
priority: medium
severity: null
milestone: M-0202
epic: null
blocked_by: [OPTS-224]
relates_to: [OPTS-224]
commits: [54ba48d4]
labels: []
created: 2026-12-25
updated: 2027-01-02
---

# OPTS-226: Editor MVP: L2 editing buffer and opts-gui view with the eight features of strategy section 3

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Status** | blocked: feature 6 (Run and Stop) needs OPTS-224, which is blocked, and the desktop checklist needs the owner's desktop. |
| **Area** | scripting language, runtime, editor |
| **Strategy item** | T7 in [219-strategy.md](../../../dev/research/opts-scripting/219-strategy.md), section 5 |

## Summary

Editor MVP: L2 editing buffer and opts-gui view with the eight features of strategy section 3. Decisions D1 to D8 of the strategy are accepted (2026-12-25).

## Depends on

- OPTS-220, OPTS-224, OPTS-225

## Acceptance criteria

- Acceptance A8 passes; the problems list shows T2 diagnostics.
- Follows `CLAUDE.md`: agent worktree, every cargo call under `flock /home/user/opts-build.lock`, no attribution in commits.

## Clean-room note

The language is OPTS's own. No OMSI script syntax or text is used (ADR-0002).

## Feature state (strategy section 3)

| # | Feature | State |
| :--- | :--- | :--- |
| 1 | Open and save one `.script` file from a fixed folder | open: buffer has `load` and `is_dirty`/`mark_saved`; file I/O and the folder are in the view |
| 2 | Insert, delete, select, cut, copy, paste, undo, redo | partly done in L2 (`54ba48d4`); keyboard layout mapping open in the view |
| 3 | Line numbers, caret line and column, scrolling | partly done: `line_col`, `line_count` in L2; rendering and scrolling open |
| 4 | Highlighting from the language lexer, design tokens | open |
| 5 | Problems list with marker from checker diagnostics | open (checker on master as `11d04e13`) |
| 6 | Run and Stop with output panel | open: waits for OPTS-224 (T5) |
| 7 | Every command has an action id reachable through `ui.action` | open |
| 8 | Localisation keys and tooltips | open |

Acceptance A8 is open. The problems-list check is open.

## Open items

- `opts-gui` view on `bevy_text::EditableText` (Option A, OPTS-225 verdict): features 1, 3 to 8, and the undo caveat from OPTS-225 (undo is not built into the widget; the L2 buffer now provides it).
- Run and Stop (feature 6): after OPTS-224.
- Keyboard layout mapping and pointer selection: view work.
- Acceptance A8 and the problems-list check: after the view and actions exist.

## Decision brief (2026-12-31)

Three open questions.

### Q1. Keep the current view on `bevy_text::EditableText` (Option A), or switch?
- **A. Keep Option A (recommended).** Benefit: the verdict is already written. Cost: undo is not built into the widget, so the L2 buffer has to supply it (already done in `54ba48d4`). Risk: keyboard layout and pointer selection are not tested until the view exists.
- **C. Switch to a custom text view.** Benefit: full control of caret, scroll and undo. Cost: new rendering work before the eight features can start. Risk: delays milestone M-0202.
- **Evidence:** `docs/planning/issues/tasks/OPTS-225-editor-spike-500-line-multi-line-buffer-on-bevy-editabletext-written-v.md:25` (verdict: keep Option A; undo fails in the widget); ticket lines 63-65; `docs/dev/research/iss226-editor-mvp-handback.md` (L2 buffer built, view open).
- **If the owner defers:** view work continues on Option A; nothing is blocked.
- **Owner needs:** confirm the OPTS-225 verdict. No data needed.

### Q2. Should feature 6 (Run and Stop with output panel) wait for OPTS-224, or ship without it?
- **a. Wait (status quo).** Benefit: the MVP is complete as written. Cost: the MVP waits for OPTS-224, which is in backlog. Risk: M-0202 stalls behind OPTS-223 and OPTS-224.
- **b. Ship the MVP without feature 6 and add Run later (recommended).** Benefit: the editor becomes usable sooner. Cost: the MVP is incomplete. Risk: acceptance A8 may need feature 6; this is unverified because the strategy's section 5 acceptance text was not checked in full.
- **c. Show a disabled Run button with a message.** Benefit: the gap is visible. Cost: throwaway UI.
- **Evidence:** ticket lines 55, 64 and 66; `docs/dev/research/opts-scripting/219-strategy.md:129-141` (T5 before T7).
- **Recommendation:** b, if A8 does not depend on feature 6 (check first). Otherwise a.
- **If the owner defers:** the ticket stays in-progress and Run stays blocked on OPTS-224.
- **Owner needs:** choose a, b or c. If b, confirm whether acceptance A8 needs feature 6.

### Q3. Who runs the desktop checklist from OPTS-225?
Headless tests cannot show caret, pointer or scroll behaviour. The OPTS-225 verdict lists a desktop checklist as open (OPTS-225 line 25).
- **a. Owner runs the checklist once, after the view exists (recommended).** Benefit: a real verdict. Cost: owner time. Risk: the checklist finds problems late.
- **b. Rely on headless tests only.** Benefit: no owner time. Cost: the UI is unverified. Risk: high.
- **Recommendation:** a, combined with the feature 3 check.
- **Owner needs:** a desktop session of unknown length (unverified; the checklist content was not read).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Keep `bevy_text::EditableText`; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q2.** Decision 2027-01-02: The first version ships without Run and Stop; they follow with OPTS-224. T7 of the strategy is complete only then; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q3.** Open on 2027-01-02, not decided. Recommendation: Run the desktop checklist once the view exists; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).

## Blocked (2027-01-02)

2027-01-02 swarm b09: blocked, feature 6 (Run and Stop) needs OPTS-224, which is blocked, and the desktop checklist needs the owner's desktop.

Decision 0097 (Q2) lets a first version ship without Run and Stop, but T7 is complete only with them. The `opts-gui` view (features 1, 3 to 5, 7, 8) is not on master and can be built before OPTS-224 lands.
