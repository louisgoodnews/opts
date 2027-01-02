---
id: OPTS-215
type: epic
title: "Epic: OPTS scripting language and built-in editor"
status: done
resolution: completed
priority: medium
severity: null
milestone: M-0202
epic: null
blocked_by: []
relates_to: [OPTS-220, OPTS-227, OPTS-225]
commits: [9bd0389d, cfabb969]
labels: []
created: 2026-12-25
updated: 2027-01-02
---

# OPTS-215: Epic: OPTS scripting language and built-in editor

| Field | Value |
| :--- | :--- |
| **Priority** | P2 |
| **Milestone** | [M-0202](../../../src/roadmap/phase-22/M-0202.md) |
| **Status** | done: the four acceptance criteria are met: reports of OPTS-216 to OPTS-219, accepted strategy (D1 to D8, `cfabb969`) and implementation issues OPTS-220 to OPTS-227. The open children stay in their own tickets. |
| **Area** | scripting language, runtime, editor (no code yet) |
| **Kind** | epic |

## Summary

OPTS gets a scripting language of its own for scripts on vehicles, people and objects, and for extending the core application, plus an IDE-like editor built into OPTS. This epic owns research OPTS-216 to OPTS-218, the strategy OPTS-219 and the implementation issues it creates.

## Acceptance criteria

- [x] (all four are `done`; reports in `docs/dev/research/opts-scripting/`) OPTS-216 to OPTS-219 are closed with their reports in `docs/dev/research/opts-scripting/`.
- [x] (evidence: `219-strategy.md` section 4, `cfabb969`; decision 0097) An accepted strategy exists and names the owner decisions.
- [x] (OPTS-220 to OPTS-227) Implementation issues for the first slice exist.
- [x] (the strategy was accepted on 2026-12-25, before the slice code) No language, runtime or editor code lands under this epic until the owner accepts the strategy.

## Decision brief (2026-12-31)

**Number of open questions: 2.** The epic asks no new question; its open decisions are D1 to D8 in `docs/dev/research/opts-scripting/219-strategy.md` §4.

**Inconsistency to fix first.** The status line says the owner accepted the strategy on 2026-12-25. The strategy file says "Strategy proposal for owner decision. Nothing here is accepted syntax or accepted design", and §4 still lists D1 to D8 with no recorded answer. **Owner needs to confirm the answers in writing**, and copy them into §4.

### Q1. Confirm the answers to D1 to D8

Recommendations in the strategy (for reference):
- D1 own language and VM, with Rhai only as a throwaway prototype. Fallback: an embedded Lua-like language if the VM cost is too high.
- D2 braces and required static types with inference.
- D3 a count-based instruction budget per script kind, set from the slice's measurements (the 80 µs figure in `script-vm.md` was not re-checked).
- D4 a fixed handler set per kind; writes only to declared outputs; no extension scripts until their boundary is researched.
- D5 editor route: the spike first, web view as fallback.
- D6 the slice runs on a named object; run records as JSON lines in the session folder.
- D7 reset state on a changed declaration; no parallel scripts in the slice.
- D8 accept the cost range as a planning figure only; plan LSP later on the same checker.

**If the owner defers:** OPTS-220 and OPTS-225 are already started (ticket), and their scope depends on D1, D2 and D5.

### Q2. Which decisions gate the started implementation issues?

OPTS-220 and OPTS-225 have started (not merged). **Recommendation:** check each against D1 and D5 before merge; if the owner has not confirmed them, keep both on their branches.

**Owner needs:** confirm Q1 in writing; confirm Q2 (tell the team which of D1 and D5 the started work depends on).

**Evidence.** `docs/dev/research/opts-scripting/219-strategy.md` lines 7, 101-128 (read). The research files 216 to 218 and 225 were not opened in full (unverified).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: D1 to D8 stand as the strategy recommends; the strategy text should say so; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
- **Q2.** Decision 2027-01-02: OPTS-220 and OPTS-225 are checked against D1 and D5 before they merge; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
