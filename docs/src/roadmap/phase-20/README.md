# ⚡ Phase 20: Performance and machine utilisation

*Goal: turn the performance paradigm audit into measured work. First make every measurement trustworthy on an idle machine, then remove the traffic tick scans, the tile spawn spikes, the mirror cost and the coordinator scan, then the work that the measurements justify (merging, ground composition, allocation, zero-copy reads, derived data). Each change must beat its own before and after figures outside the run-to-run spread.*

**Status:** 🟡 In progress. Proposed 2026-12-11 from the [performance paradigm audit](../../../dev/audits/perf-paradigms-2026-12-11.md) (read-only; no source file was edited, no build run, no game started). M-0185 is done (2026-12-13, `5cddc00a`), M-0183 and M-0184 are in progress; M-0187 is in progress (cadence in code, measurement open), M-0188 is in progress (indexed coordinator lookup merged), M-0186 is in progress (tile spawn cap on `agent/wave-157`), M-0189 is in progress (the static merging setting, ISS-183), M-0190 to M-0200 are not started. The owner answered all ten questions of section 9 of the audit on 2026-12-11; each answer is recorded in its decision issue (ISS-180 to ISS-189) and in the milestone it affects. The checklist is in [`ROADMAP.md`](../../../../ROADMAP.md) (Phase 20); this page holds the details.

## Sequencing (owner, 2026-12-11)

1. M-0183 (R1) goes first, on an idle machine, before any other change.
2. The top-10 recommendations R2 to R10 are approved to start, in the order of the milestone table. N2 (inside M-0185) waits for M-0184 (determinism rules). M-0192 (R9) is measurement only until its measurements justify a build.
3. Derived-data work (M-0193, R10) starts with the instancing meshes of M-0189.
4. Novel paradigms (owner, 2026-12-11): N1 and N4 are adopted (changed 2026-12-11, replacing the earlier research spikes); C4 and C3 follow once the N1 and N4 designs are signed off. N2, N3, N5, N6, N8 and N9 start as research spikes; N2 only after M-0184. N7 is adopted with the mirror refresh change, checked visually. C1 (`opts-spatial-lanes`) is created with the traffic tick work. C2 waits for zero-copy measurements. C5 (`opts-simd-math`) is measured first: a scalar version and a bench, and the crate is created only if the bench shows the gain (changed 2026-12-11, replacing 'create now'). C6 is deferred.

## Milestones (execution order)

| Milestone | Title | Priority | Issues | Request group |
| :--- | :--- | :--- | :--- | :--- |
| [M-0183](M-0183.md) | Measurement trustworthiness | 🟠 High | ISS-155, ISS-185 | (a) |
| [M-0184](M-0184.md) | Determinism rules for order and float paths | 🟠 High | ISS-188, ISS-191 | (m) |
| [M-0185](M-0185.md) | Traffic tick data structures | ✅ Done 2026-12-13 | ISS-156, ISS-184 | (b) |
| [M-0186](M-0186.md) | Tile spawn budget | 🟠 High | ISS-157, ISS-165, ISS-177, ISS-181 | (c) |
| [M-0187](M-0187.md) | Mirror-camera cost | 🟠 High | ISS-158, ISS-171, ISS-180, ISS-189 | (d) |
| [M-0188](M-0188.md) | Tile coordinator and load path | 🟠 High | ISS-160, ISS-169, ISS-186 | (f) |
| [M-0189](M-0189.md) | Static merging and instancing | 🟡 Medium | ISS-159, ISS-170, ISS-183 | (e) |
| [M-0190](M-0190.md) | Ground composition off the frame thread | 🟡 Medium | ISS-161, ISS-178, ISS-182 | (g) |
| [M-0191](M-0191.md) | Allocation and scratch buffers | 🟡 Medium | ISS-162 | (h) |
| [M-0192](M-0192.md) | Zero-copy read path for OMSI tiles and meshes | 🟢 Low | ISS-163, ISS-175, ISS-182 | (i) |
| [M-0193](M-0193.md) | Content-addressed derived-data store | 🟡 Medium | ISS-164, ISS-168, ISS-176, ISS-187 | (j) |
| [M-0194](M-0194.md) | Script-tape compilation (research) | 🟢 Low | ISS-167 | (k) |
| [M-0195](M-0195.md) | Arc-length lookup tables for lanes (research) | 🟡 Medium | ISS-172, ISS-184 | (k) |
| [M-0196](M-0196.md) | New crate C1: `opts-spatial-lanes` (ADR-gated) | 🟡 Medium | ISS-173, ISS-174, ISS-184 | (l) |
| [M-0197](M-0197.md) | New crate C2: `opts-omsi-view` (ADR-gated) | 🟢 Low | ISS-175, ISS-182 | (l) |
| [M-0198](M-0198.md) | New crate C3: `opts-derived` (ADR-gated) | 🟡 Medium | ISS-176, ISS-187 | (l) |
| [M-0199](M-0199.md) | New crate C4: `opts-frame-ledger` (ADR-gated) | 🟠 High | ISS-177, ISS-181 | (l) |
| [M-0200](M-0200.md) | New crate C5: `opts-simd-math` (ADR-gated) | 🟡 Medium | ISS-178, ISS-182, ISS-188 | (l) |

C6 (`opts-gpu-cull`) is deferred and has no milestone: [ISS-179](../../../planning/issues/tasks/ISS-179-perf-c6-opts-gpu-cull-deferred.md).

## Where each part of the audit lands

| Audit item | Milestone | Issue |
| :--- | :--- | :--- |
| Top 10 recommendation 1 (measurements) | M-0183 | ISS-155 |
| Top 10 recommendation 2 (traffic tick) | M-0185 | ISS-156 |
| Top 10 recommendation 3 (spawn budget) | M-0186 | ISS-157 |
| Top 10 recommendation 4 (mirror cost) | M-0187 | ISS-158 |
| Top 10 recommendation 5 (static merging) | M-0189 | ISS-159 |
| Top 10 recommendation 6 (coordinator) | M-0188 | ISS-160 |
| Top 10 recommendation 7 (ground composition) | M-0190 | ISS-161 |
| Top 10 recommendation 8 (allocation) | M-0191 | ISS-162 |
| Top 10 recommendation 9 (zero-copy read) | M-0192 | ISS-163 |
| Top 10 recommendation 10 (derived data) | M-0193 | ISS-164 |
| N1 frame ledger | M-0186 | ISS-165 |
| N2 snapshot-then-commit traffic | none (research spike) | ISS-190 |
| N3 script tape | M-0194 | ISS-167 |
| N4 content-addressed store | M-0193 | ISS-168 |
| N5 index sidecar | M-0188 | ISS-169 |
| N6 spawn batches | M-0189 | ISS-170 |
| N7 mirror reprojection | M-0187 | ISS-171 |
| N8 arc-length tables | M-0195 | ISS-172 |
| N9 class collision grids | M-0196 | ISS-173 |
| C1 `opts-spatial-lanes` | M-0196 | ISS-174 |
| C2 `opts-omsi-view` | M-0197 | ISS-175 |
| C3 `opts-derived` | M-0198 | ISS-176 |
| C4 `opts-frame-ledger` | M-0199 | ISS-177 |
| C5 `opts-simd-math` | M-0200 | ISS-178 |
| C6 `opts-gpu-cull` (deferred) | none | ISS-179 |
| Section 7 measurement plan | M-0183 (and each milestone's acceptance) | ISS-155 |
| Section 8 determinism | M-0184 | ISS-188 |
| Section 8 `unsafe` policy | M-0190, M-0192, M-0197, M-0200 | ISS-182 |
| Section 8 clean-room | M-0192, M-0193, M-0194 | ISS-168 |
| Section 8 file size | M-0185 and every code milestone | none (rule) |
| Owner questions 1 to 10 | see table below | ISS-180 to ISS-189 |

Owner decisions (2026-12-11): Q1 halve mirror refresh from ladder level 1 or 2; Q2 frame ledger across systems, visible spawn delay accepted; Q3 `unsafe` in one reviewed crate each, reviewed before merge; Q4 static merging productised behind a user setting; Q5 ADR 0065 approved, new crate; Q6 60 fps high, 30 fps low; Q7 cold-measure the two other maps; Q8 keep the existing 4 GiB limit (changed from raising it); Q9 determinism page first; Q10 delayed mirror accepted, checked visually.

Owner questions: Q1 mirror ladder (M-0187, ISS-180); Q2 frame ledger and spawn delay (M-0186, ISS-181); Q3 `unsafe` (M-0190, ISS-182); Q4 static merging setting (M-0189, ISS-183); Q5 traffic index ADR and crate or module (M-0196, ISS-184); Q6 frame target (M-0183, ISS-185); Q7 cold load of the other maps (M-0188, ISS-186); Q8 derived-data cache size (M-0193, ISS-187); Q9 determinism page (M-0184, ISS-188); Q10 mirror lag acceptance (M-0187, ISS-189).

The audit's §4 standard paradigms are not separate work items: they are reference for the milestones above. The crate table (§3) rows marked P2 with "none" are not work items in this phase.

## ADRs needed (proposed numbers, not written)

Owner approved ADR 0065 (Q5) on 2026-12-11; it is still written in M-0196, not now.

The audit proposes ADR 0065 to 0069 for the new crates. Two more are needed. None of them is written by this phase's planning step; each is written when its milestone starts.

| Number | Subject | Milestone | Decision |
| :--- | :--- | :--- | :--- |
| 0065 | C1 `opts-spatial-lanes` (approved as a new crate, Q5) | M-0196 | Q5 |
| 0066 | C2 `opts-omsi-view`; safe reader first | M-0197 | Q3 |
| 0067 | C3 `opts-derived`, cache rule and clean-room | M-0198 | Q8 |
| 0068 | C4 `opts-frame-ledger`, or extension of `opts-stream-budget` | M-0199 | Q2 |
| 0069 | C5 `opts-simd-math`, scalar reference and float rules | M-0200 | Q3 and M-0184 |
| 0070 | Determinism rules (replaces the stub's gap); accepted 2026-12-13 (option A), `docs/decisions/0070-determinism-rules.md` | M-0184 | Q9 |
| 0071 | `unsafe` exception policy (only if Q3 chooses option B) | M-0190 | Q3 |

If Q1 accepts a mirror-ladder change, it is recorded in the M-0187 milestone and needs no ADR unless the owner asks for one.

## Rules

Docs only for this planning step. Code milestones follow `CLAUDE.md`: measurements on an idle machine under the M-0183 protocol, the full test gate before each commit, and no change counts without the run-to-run spread. Files of at most 150 code lines and functions of at most 80 lines (`scripts/structure_audit.py`).

## Relations

Phase 5 (tooling and performance) holds the benchmark and LOD work this phase builds on. Phase 12 owns the instancing and visual-fidelity items that M-0189 and M-0187 touch. Phase 10 owns the traffic and vehicle work that M-0185 touches. `docs/planning/BOARD.md` lists these milestones in its Backlog.
