# Owner briefs: OPTS-181 and OPTS-184 (proposal, 2027-01-01)

| Field | Value |
| :--- | :--- |
| **Tickets** | [OPTS-181](../../planning/issues/tasks/OPTS-181-perf-q2-frame-ledger-delay.md) (owner Q2), [OPTS-184](../../planning/issues/tasks/OPTS-184-perf-q5-traffic-index-crate.md) (owner Q5) |
| **Audit** | [perf-paradigms-2026-12-11](../audits/perf-paradigms-2026-12-11.md) §5 N1, §6 C1, C4, §9 questions 2 and 5 |
| **Status of this document** | **Proposal.** It does not decide anything. The owner decides. Ticket status, resolution and priority are unchanged. |
| **Method** | Desk research: ticket, audit, decision memo, the 2026-12-24 research notes, roadmap pages, and a read of the cited code. No build, no run, no benchmark. |

Paths are repository-relative, line numbers as read on `origin/master` at `883e40eb`.

---

## Part A: OPTS-181, frame ledger and visible spawn delay

### A.1 What is already decided

The owner decided on 2026-12-11: a frame ledger across systems (audit N1, C4) and a visible spawn delay (a tile pops in later) are accepted. On 2026-12-12 the owner set the growth threshold for time to the last tile at 30 % (`docs/src/roadmap/phase-20/M-0186.md:34`, `:36`, `:38`, `:45`). The open part is not the decision itself but how the rule is measured and where the ledger lives.

### A.2 Evidence from the code

- The only frame budget is a wall-clock `FrameBudget`: a limit, a start instant, and an optional entity cap (`crates/opts-stream-budget/src/frame.rs:9-17`). `allow()` always lets the first item of a frame start, then only while elapsed time is below the limit and charged entities are below the cap (`frame.rs:44-55`).
- The entity cap is `TILE_SPAWN_ENTITY_CAP = 500` (`frame.rs:7`). It is applied only in the tile streaming path (`crates/opts-world-load/src/tile/streaming.rs:162-169`), and a zero budget means one whole tile per frame (`streaming.rs:162`, `crates/opts-world-load/src/load_job.rs:90-91`).
- The default limit is 8 ms (`docs/src/architecture/hybrid-streaming.md:65`). The same page says that a separate per-regime budget is not implemented (`hybrid-streaming.md:67`).
- No `opts-frame-ledger` crate exists (`crates/` has no such directory). No "time to the last tile" metric was found in `crates/`; the 2026-12-24 note records the same search (`docs/dev/research/iss181-2026-12-24.md` §2).
- The M-0186 roadmap says the metric is "recorded" (`M-0186.md:45`). That does not match the code. The roadmap should not be read as evidence that a metric exists.
- The 40 to 80 ms spike figure is cited from `docs/src/architecture/performance-profiling.md:33-36`. Not re-measured here.

### A.3 Options

1. **Ledger by extending `opts-stream-budget`** (audit C4, "could be an extension"). `FrameBudget` becomes one cost class; quotas and the measured p90 are added in the same crate. Benefit: no new crate, no new ADR. Cost: the L2 crate grows beyond one budget type. Risk: low.
2. **New L2 crate `opts-frame-ledger`** with ADR 0068 (audit C4; `M-0186` and OPTS-177 point at M-0199). Benefit: clean separation; the audit wants L2 with no Bevy. Cost: one more crate and one ADR before any measurement exists. Risk: an unneeded cut, as with OPTS-184.
3. **Entity cap only, no ledger yet** (the 2026-12-24 note, option 3). The cap already exists (`TILE_SPAWN_ENTITY_CAP`), so this is the smallest step. Benefit: no new design. Cost: does not answer the decided N1 design. Risk: the ledger decision stays open longer.

### A.4 Most plausible option (proposal)

**Option 1 first, with the metric defined before any code.** The decision is already recorded, so the cheapest path that keeps it is to extend `opts-stream-budget` and add the metric. The crate question does not need an ADR until a second cost class exists. This matches the 2026-12-27 decision memo: "Metrik definieren, nicht neu entscheiden" (`docs/dev/research/decision-memos-2026-12-27.md:94`).

For the 30 % rule, the most plausible definition is the one the audit already sketches: wall-clock time from the first streaming request to the last tile spawned, median of five runs on a fixed flight (audit N1, `docs/dev/audits/perf-paradigms-2026-12-11.md:240`). Frame count is a weaker alternative because it hides the frame duration.

### A.5 What the owner still has to check

1. **Metric.** Confirm the definition of "time to the last tile" (wall clock, median of five, fixed flight) and name the flight. The audit names the Spandau route; the streaming doc is cited by the ticket. Without this the 30 % rule cannot be applied to any change.
2. **OPTS-177 (C4).** It says "deferred until the N1 design is signed off" (`docs/planning/issues/tasks/OPTS-177-perf-c4-opts-frame-ledger.md`). Is the 2026-12-11 decision that sign-off? The research note asks the same (`iss181-2026-12-24.md` §5.1).
3. **Crate or extension.** The audit says the owner decides (`perf-paradigms-2026-12-11.md:373-380`, ADR 0068). Choose option 1 or 2.
4. **Entity cap.** Is the OPTS-157 cap part of N1 or a separate step (`iss181-2026-12-24.md` §5.3)?
5. **p99 scope.** Does the p99 target of 25 ms (audit §7.4) apply during streaming only, or to a whole drive?

---

## Part B: OPTS-184, traffic index: new crate or module

### B.1 What is already decided

On 2026-12-11 the owner approved ADR 0065 and chose a new crate `opts-spatial-lanes` (`docs/planning/issues/tasks/OPTS-184-perf-q5-traffic-index-crate.md`, Decision). The ticket's own status says the crate-or-module check is to be repeated after the M-0196 bench. The M-0196 gate requires the ADR to be accepted before the crate is created (`docs/src/roadmap/phase-20/M-0196.md:42`).

### B.2 Evidence from the code and docs

- `crates/opts-spatial-lanes` does not exist. `crates/opts-traffic-lanes/` exists with `src/` (`blinker.rs`, `conflict.rs`, `geometry.rs`, `graph.rs`, `lib.rs`, `neighbours.rs`) and `tests/`.
- ADR 0065 is not in `docs/decisions/`. The directory has entries 0061 to 0064 and 0070 to 0094, so 0065 is still free. The audit calls it "the next free number" (`perf-paradigms-2026-12-11.md:344`).
- **The ADR numbers are reserved in different places.** The audit gives ADR 0065 to the traffic index (§6 C1), ADR 0066 to C2, ADR 0067 to C3 and ADR 0068 to C4. Nothing in the directory contradicts this yet, but the block is not reserved anywhere.
- **M-0185 has landed part of the speed-up without the crate.** It is Done (2026-12-13, `docs/src/roadmap/phase-20/M-0185.md`, status row). Its leader lookup is now a binary search over the sorted per-lane list (`crates/opts-traffic/src/agent/gaps.rs:38-40`). The M-0185 text still names the old linear `position` at `gaps.rs:38` (`docs/src/roadmap/phase-20/M-0185.md`, the leader lookup item), so that text is out of date.
- **The phantom scan is still there.** `add_phantoms` still rebuilds arc-length samples for every lane on each call (`crates/opts-traffic/src/obstacles.rs:84-97`). The research note could not find the "phantom-scan block skip" named in M-0185's closing note (`iss184-2026-12-24.md` §2), and it is not in `obstacles.rs`. Where it is, or whether it exists, is unverified.
- **The point-at loop is still there.** `blocked_by_obstacle` calls `point_at` once per step along the lane inside a loop (`crates/opts-traffic/src/obstacles.rs:56-65`). This is the N8 target (audit §5 N8).
- **Where the lane data lives.** The lane index (`agents_by_lane`, refilled twice per step at `crates/opts-traffic/src/agent/step.rs:20` and `:25`) sits in `opts-traffic`, not in `opts-traffic-lanes`. A module move into `opts-traffic-lanes` therefore touches agent state as well as geometry. This is the main technical reason to check the module option again.
- `opts-traffic-lanes` holds the geometry (`geometry.rs:59`, `point_at`) and the graph. Its layer and dependency rules have to be checked before a module is placed there (`CONTRIBUTING.md`, crate table, around line 50).

### B.3 Options

1. **Module first, inside `opts-traffic-lanes`** (the owner's alternative, in the decision memo: "Modul zuerst", `docs/dev/research/decision-memos-2026-12-27.md:35`). Benefit: no new crate and no new ADR boundary until a bench shows a need. Cost: a later move if a crate is needed. Risk: low.
2. **New crate `opts-spatial-lanes` as decided**, with ADR 0065 written and accepted first (M-0196 gate). Benefit: follows the 2026-12-11 decision. Cost: one more L2 crate before the bench exists; the agent-state side of the index would have to move or be split. Risk: an unneeded cut.
3. **Bench first, then decide** (the decision memo's "Messung" for OPTS-174, `decision-memos-2026-12-27.md:31`). Not really a third crate option, but it is the condition for both options 1 and 2 to be chosen on evidence.

### B.4 Most plausible option (proposal)

**Option 1, with a bench as the trigger for option 2.** The speed-up that matters (the leader scan, M-0185) already landed without a crate. The remaining work (N8 arc-length tables, the phantom scan) is still small and local. The decision memo recommends the same (`decision-memos-2026-12-27.md:68`, "Modul zuerst ... bis der Bench zeigt, dass ein Crate nötig ist").

The owner can keep the 2026-12-11 decision in the record and still make option 1 the first step. That means writing the decision down as "re-checked after the bench, module first", rather than overwriting it.

### B.5 What the owner still has to check

1. **Re-check allowed.** Confirm that the 2026-12-11 crate decision may be re-checked now, as the ticket already anticipates. This is a change of plan for a decided item, so the owner has to say it.
2. **Bench.** Name the bench and its threshold. The audit names `opts-benchmark/benches/traffic.rs` and a 1 ms target for 5 000 agents and 50 obstacles (`perf-paradigms-2026-12-11.md:350-352`, estimate). Neither exists in its final form yet.
3. **ADR 0065 timing.** The ticket says the ADR is written when M-0196 starts; the M-0196 gate says it must be accepted before the crate. Both cannot hold for a new crate without reading the ADR text first. Decide whether the ADR is needed at all for option 1.
4. **Where the agent-state index belongs.** Decide whether agent lane indices stay in `opts-traffic`, or move to the new place, before any module is chosen.

---

## Part C: Summary for the owner

| Ticket | Decided (2026-12-11) | Still open | Proposal |
| :--- | :--- | :--- | :--- |
| OPTS-181 | Frame ledger; visible spawn delay; 30 % threshold | Metric for time to last tile; C4 crate or extension; OPTS-177 status | Extend `opts-stream-budget`; define the metric first |
| OPTS-184 | ADR 0065 approved; new crate | Crate or module after the bench; ADR timing | Module first in `opts-traffic-lanes`; crate only after the bench shows a need |

## Not verified

- The 40 to 80 ms spike figure (`docs/src/architecture/performance-profiling.md:33-36`) was read, not measured.
- The content of `crates/opts-traffic-lanes` was not reviewed file by file beyond the module list.
- The "phantom-scan block skip" from M-0185 was not found; it may be in a file not read here.
- No benchmark, build or test was run (no `cargo`, as instructed).
- ADR number reservations (0065 to 0068) are inferred from the audit and tickets; no decision record reserves them.
