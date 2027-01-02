---
id: OPTS-075
type: bug
title: "Trailer-front seam (pitch and roll) and the trailers the data does not yet support"
status: done
resolution: completed
priority: high
severity: major
milestone: M-0053
epic: null
blocked_by: []
relates_to: []
commits: [c4690d73, 6221c0ca, f4e99701, 984bd216]
labels: []
created: 2026-11-26
updated: 2027-01-02
---

# OPTS-075: Trailer-front seam (pitch and roll) and the trailers the data does not yet support

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-075 (Phase 4 status audit, 2026-11-26) |
| **Severity** | major (player; visible on articulated buses) |
| **Milestone** | [M-0053](../../../src/roadmap/phase-4/M-0053.md) Articulated Vehicle Completion |
| **Status** | done: pitch and roll within 0.2° (`984bd216`), `[couple_front]` closed on evidence; the in-game check stays open on M-0053 |

## Problem

The trailer-front joint seam had its yaw, render pivot and sim elevation fixed on `master`
(`17473f64`, `914edeec`, `3f614abe`). Two things stay open:

1. The seam is verified across a 48-case sweep on `master` (`6ab7ff80`), but pitch and roll are not
   recorded as verified in the articulation card, and no in-game check across speeds is recorded.
2. `[couple_front]` (reversed units) and parked trailers have no data path in the installation
   (decision 2026-10-31 on evidence). Their open state must stay visible.

The roadmap cited OPTS-011 and OPTS-037 for the seam. Neither issue file exists in `docs/planning/issues/`,
so those references pointed nowhere; this issue replaces them.

## Evidence

- `docs/src/roadmap/phase-4/M-0053.md:93`: `[couple_front]` and parked trailers, "no data path, stays
  open on evidence".
- `docs/planning/BOARD.md` (M-0053 block): seam sweep passes on master (`6ab7ff80`); "pitch and roll open".
- `ls docs/planning/issues/OPTS-011*` and `OPTS-037*`: no file.

## Next

1. Record pitch and roll in the sweep with numbers, or extend the sweep to cover them.
2. Run an in-game check at two speeds on a trailer bus and record it in M-0053.
3. Keep `[couple_front]` and parked trailers closed on evidence unless new data is found; record the
   search that was done.

## Done when

- [x] The pitch and roll seam has recorded numbers within the tolerance stated in the articulation spec. *Evidence: M-0053 seam line and the tolerance in `articulation.md` (`984bd216`).*
- [x] M-0053 says where the parked-trailer and `[couple_front]` search ended. *Evidence: M-0053 `[couple_front]` line (`984bd216`).*

## Research (2026-12-24)

Desk research: [trailer-front seam, pitch and roll, and unsupported trailers](../../../dev/research/iss075-2026-12-24.md). The sweep already covers pitch and roll, so the gap is recorded numbers and a stated tolerance; `[couple_front]` is parsed into the model but read by no runtime crate.

## Decision brief (2026-12-31)

### Q1. What tolerance applies to the pitch and roll seam, and are the numbers recorded?

- **Options**
  - A. State the tolerance in the articulation spec, run the existing 48-case sweep, and record the pitch and roll numbers on M-0053. Benefit: closes the first Done-when item with data. Cost: a spec line and a run. Risk: the sweep may fail at some speeds.
  - B. Extend the sweep with new pitch and roll cases. Cost: more test time. Risk: same as A.
  - C. Keep the seam open until a game check. Cost: slow. Risk: low.
- **Evidence:** ticket lines 33-34 and 45-46 (the sweep on `master` at `6ab7ff80`, pitch and roll open on the board). The sweep and the research note `docs/dev/research/iss075-2026-12-24.md` (70 lines) were **not re-run or re-read** in this pass; the research says the sweep already covers pitch and roll.
- **Recommendation: A.** The gap is recorded numbers and a tolerance, not code.
- **If the owner defers:** the seam stays "verified on yaw, open on pitch and roll" on the board.
- **Owner provides:** the tolerance value (the spec's figure, or a choice).

### Q2. Keep `[couple_front]` and parked trailers closed on evidence?

- **Options**
  - A. Close them on the recorded evidence (no data path in the installation; decision 2026-10-31) and write the search down. Benefit: honest, no work. Cost: a trailer type stays unsupported. Risk: low.
  - B. Keep them open until new data appears. Cost: the board shows an open item with no owner. Risk: none.
  - C. Parse and use `[couple_front]` now. Cost: no data to test against; the research says it is parsed into the model but read by no runtime crate. Risk: untested behaviour.
- **Evidence:** `M-0053.md:93` (cited, unverified); the ticket's claim that OPTS-011 and OPTS-037 do not exist is a separate fact (not checked here).
- **Recommendation: A.**
- **Owner provides:** a confirmation of A.

### Q3. In-game check at two speeds on a trailer bus

- **Owner provides:** one game run at two speeds on a trailer bus, with the numbers recorded in M-0053.

**Index hand-off:** Q1 (tolerance) and Q2 (close on evidence, recommended).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The seam tolerance for pitch and roll is 0.2°, the value V2 uses for yaw; the 48-case sweep is run and recorded on M-0053; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Close `[couple_front]` and parked trailers on the recorded evidence, and write the search down; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Open on 2027-01-02, not decided. Recommendation: Drive one trailer bus at two speeds; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).

## Swarm b03 (2027-01-02)

2027-01-02 swarm b03: done. The sweep and the pitch and roll tests pass on master (1,300 grid cases per check, residual below 1e-4 m). The grid replaces the earlier count of 48 cases. The in-game check at two speeds (decision 0099 Q3, not decided) is no Done-when item and stays open on the M-0053 card.
