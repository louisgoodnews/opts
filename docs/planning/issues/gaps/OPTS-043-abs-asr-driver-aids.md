---
id: OPTS-043
type: gap
title: "ABS and ASR driver aids are not evidenced"
status: backlog
resolution: null
priority: low
severity: minor
milestone: M-0165
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-11-22
updated: 2027-01-02
---

# OPTS-043: ABS and ASR driver aids are not evidenced

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-043. Research item RG-02 in the [feature report](../../../audit/feature-research-omsi-lotus-2026-11-22.md), section 4 |
| **Severity** | minor (provisional; rises to major if the scripts supply the aids and OPTS does not run them) |
| **Milestone** | [M-0165](../../../src/roadmap/phase-18/M-0165.md) ABS and ASR Driver Aids (proposed 2026-11-22) |
| **Status** | open: in scope by owner decision 2026-11-22, milestone M-0165 proposed (not approved to start); desk research 2026-12-23, see Research below. |
| **Decision memo** | decision memo: docs/dev/research/decision-memos-2026-12-27.md |

## Problem

The brake model states that it has no ABS ([brakes.rs](../../../../crates/opts-sim/src/vehicle/brakes.rs), line 8). The vehicle-functions catalogue lists ABS and ASR as functions of the vehicle ([vehicle-functions](../../../src/simulation/vehicle-functions.md), lines 117 to 122). It names the scripts that carry them: the GN92 brake script, the drive scripts for ASR, and the Urbino and `cp_asr` parts. It also states a host requirement: with wheel speeds derived from chassis speed, as today, ABS never engages.

- A grep of `crates/` for ABS or ASR logic finds no anti-lock or traction code. Wheel-slip code exists in `wheels.rs`.
- The word "ABS" does appear in `crates/opts-bevy` and `crates/opts-game/tests`, in comments about an "ABS self-test" for the ignition start (`vehicle_setup/runner.rs`, line 12; `vehicle_setup/tests/stepping.rs`, line 7; `vehicle_start/census.rs`, line 121). These are a start-up wait, not an anti-lock function. A later grep should not count them as ABS.
- The brake header says that where the vehicle's own scripts drive the brakes, the scripts stay authoritative. So a script-driven ABS may already act in OPTS, and the open question is which.

## Scope limit

Clean-room rule ([ADR-0002](../../../src/adr/0002-clean-room-policy.md)). The scripts may be read to infer logic, units and variable names, in prose only. Do not copy script text into the repository or into this file. Do not write an ABS model from OMSI internals. Any model must come from OPTS's own measurements and the public documentation.

## Work

1. Read, in prose, the ABS and ASR parts of the scripts listed in the catalogue. Record which variables each one writes (for example the brake force per axle) and which it reads (per-wheel speed).
2. Check whether OPTS reads those variables. Check whether wheel speeds are real per-wheel values or derived from chassis speed.
3. Decide one of two outcomes. If the scripts drive the aids and OPTS runs them, the gap is documentation: update the catalogue and the brake header wording. If the aids need per-wheel slip that OPTS does not have, the gap is major: assign it to M-0097 or a new proposed item.
4. Reword the "ABS self-test" comments so that a grep for ABS finds only real anti-lock code.

## Done when

- The catalogue records, in prose, which script drives ABS and ASR, and whether OPTS runs it.
- The severity is confirmed (minor or major) and the milestone decision is recorded on the register.
- Any code change is in its own issue.

## Research (2026-12-23)

Desk research: [ABS, ASR and electric state of charge: open questions](../../../dev/research/iss042-043-abs-asr-soc-2026-12-23.md).

- Answered: wheel speeds are per wheel only for the head's axles, under script drive while moving; trailer axles and the non-script path use chassis speed (section 2.1).
- Answered: ABS and ASR logic is on master (`aids.rs`, `forces.rs:74-117`, commit `53241a8e`), off by default. Its commit body says the pre-commit gate was skipped, and a grep finds no test that names it. The "no ABS logic" claim above is stale (section 2.3).
- Proposed severity: keep minor. The major trigger is not met on repo evidence; the script side is unverified (section 2.7).
- Open, for the owner with an OMSI install: which script drives ABS and ASR, and whether the stock ABS acts on OPTS's wheel speeds (work item 1; section 6).
- Open, for the test phase: add tests for the aid (none exist), read the thresholds against a source, and run the gate (section 6).
- Open, for the owner: UNECE R13 para 5.2.1.22 and Annex 13 text (snippet only; hosts not reachable), and the heavy-vehicle slip band (not found).

## Decision brief (2026-12-31)

**Question 1: Is the severity minor or major?** Major applies only if the scripts supply the aids and OPTS does not run them, or if the aids need per-wheel slip OPTS lacks.
- A. Keep minor; fix the documentation and add tests. Benefit: matches the evidence. Cost: low. Risk: a real gap is hidden until the script check runs.
- B. Raise to major. Benefit: forces the work. Cost: M-0097 or a new item. Risk: a false alarm.

*Recommendation: A.* The ticket's research says per-wheel speeds exist only for the head's axles under script drive; trailer axles use chassis speed (research section 2.1, not re-read; unverified). *If deferred:* severity stays minor; no change.

**Question 2: Which script drives ABS and ASR, and does the stock ABS act on OPTS wheel speeds?** This needs reading the vehicle scripts in prose.
- A. The owner reads the relevant parts on an OMSI installation and records the answer in prose. Benefit: decides Question 1. Cost: owner time. Risk: clean-room care needed.
- B. Leave open until the test phase. Cost: the gap stays unclear. Risk: low.

*Recommendation: A.* *If deferred:* severity stays minor, and the catalogue stays unclear.

**Question 3: Approve milestone M-0165?** It is `proposed`, not approved. Options: approve; keep proposed; fold into M-0097. *Recommendation:* keep proposed until Question 2 is answered. *If deferred:* no change.

**Question 4 (status conflict, unverified).** The ticket says the ABS and ASR logic is on master (`crates/opts-sim/src/vehicle/step/forces.rs`: ASR near line 72, ABS near line 113; `aids.rs` present), off by default, with no test. The decision memo (`docs/dev/research/decision-memos-2026-12-27.md`, item 043) calls the commit "WIP without a build", while the ticket says the gate was skipped. The owner should know whether it builds before any severity decision. *Recommendation:* add tests for `aids.rs` first (memo's first step), then decide.

**Evidence read:** `OPTS-043` Problem and Research; `crates/opts-sim/src/vehicle/brakes.rs:8` (states "no ABS"; verified); ABS and ASR references in `crates/opts-sim/src/vehicle/step/forces.rs` (verified by grep). Unverified: the UNECE R13 text the ticket cites (snippet only, per ticket).

**Owner needs:** the OMSI check (Question 2), the milestone call (Question 3).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Severity stays minor; fix the documentation and add tests; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: The relevant scripts are read on an OMSI installation and the result is recorded in prose; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: M-0165 stays proposed until Q2 is answered; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q4.** Decision 2027-01-02: Tests for `aids.rs` come before any severity change; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
