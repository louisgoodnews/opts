# Decision briefs, group 05 (2026-12-31)

Index of the decision briefs appended to 29 tickets (group 05). Each brief is the section "## Decision brief (2026-12-31)" at the end of its ticket file. No status, frontmatter or other text was changed, no ticket was created, and no board or roadmap file was edited. Nothing is decided here; each brief names a recommendation and what happens if the owner defers.

Method: each ticket read in full; its linked notes and follow-up tickets read for their status and results; file pointers checked with `sed` or `grep` in this worktree (marked "verified" in the briefs). Bench and game results are quoted from the tickets and marked as such; none were re-run (no cargo, no game data, no OMSI install).

## Index

| Ticket | Title | Questions | Recommended option for the most important question |
| :--- | :--- | ---: | :--- |
| OPTS-161 | Ground composition on the frame path | 2 | Re-scope the bench to the real path (`read_masks`, `mask_array`), trace first; close if resample is not the larger part |
| OPTS-162 | Allocation per traffic step and per bake | 3 | No global allocator; pre-size the `bake` vectors, not `flush`; owner sets a reduction target |
| OPTS-163 | Zero-copy OMSI reads | 3 | Run the three-map cold trace first; expect no-go; no memory mapping |
| OPTS-164 | Content-addressed derived data | 3 | Do not pick the first product until the cold-cost trace; the falsifier uses the chain cache in both arms |
| OPTS-165 | Frame work-budget ledger | 2 | Re-baseline the Spandau flight before writing any ledger design |
| OPTS-167 | Script tape (N3) | 1 | Keep the no-go; reopen only with op-kind counts from real vehicle scripts |
| OPTS-168 | N4 derived store | 2 | Same as OPTS-164; define both falsifier arms with the chain cache on |
| OPTS-169 | Index sidecar (N5) | 2 | No-go for the offset sidecar; measure the tile scanner (OPTS-241) after the owner confirms OPTS-240 |
| OPTS-170 | Spawn batches (N6) | 2 | Run the Spandau profile before closing; micro bench is 24.5 % against the 40 % rule |
| OPTS-171 | Mirror reprojection (N7) | 2 | Keep the slower refresh only; build reprojection only if the frame-CPU measurement still justifies it |
| OPTS-172 | Arc-length tables (N8) | 2 | No cumulative table; cache lane sample lists, gated on OPTS-238; owner sets the 1e-9 m tolerance |
| OPTS-173 | Collision grids (N9) | 2 | Run the 1.5× bench (OPTS-239) before any CSR grid; drop the per-class traffic grid |
| OPTS-174 | Spatial lanes (C1) | 3 | Module in `opts-traffic-lanes` first; crate only after the baseline |
| OPTS-175 | OMSI view crate (C2) | 2 | No new crate; safe copy removals in existing crates; no memory mapping |
| OPTS-176 | Derived crate (C3) | 2 | Keep deferred until N4 is signed off; keep the file store in `opts-bevy` |
| OPTS-177 | Frame ledger crate (C4) | 2 | Extend `opts-stream-budget` rather than a new crate, after the N1 design |
| OPTS-178 | SIMD math (C5) | 3 | Scalar structure-of-arrays code first, no `unsafe`, bit-equal to scalar |
| OPTS-179 | GPU culling (C6) | 0 | No open question found (deferred; revisit condition already set) |
| OPTS-180 | Owner Q1: mirror refresh | 3 | Keep level 1 as in code; record it as the answer |
| OPTS-181 | Owner Q2: frame ledger and spawn delay | 2 | Define time-to-last-tile on a fixed Spandau flight, median of five |
| OPTS-184 | Owner Q5: traffic index crate | 2 | Module first in `opts-traffic-lanes`; re-check the crate decision after the bench |
| OPTS-185 | Owner Q6: frame target | 1 | Add an explicit frame-target setting, 60 by default on high and 30 on low |
| OPTS-186 | Owner Q7: cold measurement of two maps | 2 | Owner runs the cold protocol on the same map set as OPTS-163 |
| OPTS-189 | Owner Q10: delayed mirror picture | 2 | Keep the slower refresh after a visual check that covers translation too |
| OPTS-191 | Replay format | 5 | Accept ADR 0071 option C (input log with keyframes), or delegate the acceptance |
| OPTS-195 | Lane-keeping assistant | 3 | Corpus check of the `[path]` width; fall back to a fixed clearance until then |
| OPTS-196 | Passenger greeting: distance, licence, game run | 3 | Distance is spatial (decision 0088, in code); no voice files in a release until the licence is confirmed |
| OPTS-197 | Mesh fidelity sign-off and size-limit test | 5 | Close the size-limit item by documentation (three tests exist); lead signs off with map and position |
| OPTS-223 | Engine boundary (T4) | 3 | Clear the stale block on OPTS-222 (done); `throttle` as a 0 to 1 fraction; typed handles |

## Items that need the owner first

1. **One measurement campaign on the owner's machine**, with the map set named (Köln plus two more, as OPTS-186 asks). One cold and frame trace run unblocks OPTS-161, 163, 164, 165, 168 and 186, and the OPTS-170 Spandau profile can run in the same window.
2. **ADR 0071 (replay format): accept option C or delegate the acceptance** (OPTS-191). Until it is accepted, no feature may claim replay support.
3. **Voice-file licence for the passenger greeting** (OPTS-196). Until the licence is confirmed, the voices stay out of any release; the tone cue is already in the code, and its licence was not checked by me.

Quick decisions that also unblock work: confirm OPTS-240 so OPTS-241 can start (OPTS-169); close OPTS-167 as no-go (OPTS-237 and OPTS-236 are done); clear the stale block of OPTS-223 on OPTS-222 (done).

## Stale premises found (for the owner's records)

- OPTS-196: the desk note and the decision memo say the greeting is non-spatial at `greeting.rs:44-46`. It is spatial in code (decision 0088; `feed.rs:117`, `greeting.rs:53-57`).
- OPTS-195: the desk note says no lane-keeping code exists. `LaneAssist` is in `crates/opts-sim/src/lane_assist.rs` and wired in `crates/opts-bevy/src/vehicle_sim/controller.rs`.
- OPTS-197: item 2 (size-limit test) is done; three tests exist in `validate_tests.rs:40,45,55`.
- OPTS-161: the ticket's target `compose_tile_ground` has no game caller (verified by grep).
- OPTS-169: the frontmatter still lists OPTS-240 as a block, although `stats_alloc` is already a dev-dependency of `opts-bevy-instancing`.
- OPTS-223: the frontmatter still lists OPTS-222 as a block; OPTS-222 is `status: done`.
- OPTS-165: the "40 to 80 ms" frames in the ticket predate the step-2 fix (current worst frame 36.9 ms per the state note).
- OPTS-171 and OPTS-189 disagree on whether reprojection is to be built.

## Pointer drift and unverified items

- `crates/opts-light-quality/src/ladder.rs:44-45` (OPTS-180 and the memo) points to level values, not the mirror rule; the rule is at `:6-7` and `:50`.
- `crates/opts-car-following/src/lib.rs:142` (OPTS-178) is a doc comment; `powf` is at `:149`.
- `crates/opts-traffic/src/gaps.rs:38` (OPTS-172, OPTS-174) was not found at that path.
- `crates/opts-traffic/src/obstacles.rs:56` (`blocked_by_obstacle`) is one line off from the ticket's `:57`; the spawn-only claim (`spawn.rs:26`) was not verified.
- `mask_array` at `crates/opts-world-load/src/tile_ground/ground.rs:78` (OPTS-161) was not found by grep.
- Not verified by me: `tile_build/steps/objects.rs:15-40` (OPTS-169), `model/cache.rs:30-45` (OPTS-176), the ADR 0065 to 0069 contents (not written), Bevy 0.20 release notes (not reachable).

## Gate and hand-back

Branch `agent/decisions-05` in worktree `/home/user/opts/.claude/worktrees/agent-a23c189599af42598`, created from `origin/master` (`ecc9fc5f`). The worktree was already isolated; I did not nest a second worktree via `scripts/agent-worktree.sh`.
