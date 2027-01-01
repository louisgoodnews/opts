# OPTS-180 and OPTS-189 against the merged mirror cadence (OPTS-158)

| Field | Value |
| :--- | :--- |
| **Issues** | [OPTS-180](../../planning/issues/tasks/OPTS-180-perf-q1-mirror-ladder.md), [OPTS-189](../../planning/issues/tasks/OPTS-189-perf-q10-mirror-lag.md), [OPTS-158](../../planning/issues/tasks/OPTS-158-perf-mirror-cost.md) |
| **Date** | 2026-12-25 (desk research: code and docs; no build, no test run, no game run) |
| **Base** | `a7bfeb65`, which contains `8e925e37` |

## Verdicts

| Item | Verdict | Status |
| :--- | :--- | :--- |
| OPTS-180: halve the mirror refresh from level 1 or 2 | **Met in code**, from level 1 | done |
| OPTS-189: accept a delayed mirror picture, with a visual check | **Partly met**: the slower refresh is in code, the visual check is not recorded, there is no reprojection | in progress |

## OPTS-180

* The decision: "Mirror refresh is halved from ladder level 1 or 2 (option 1). Implement in M-0187."
  (`OPTS-180-perf-q1-mirror-ladder.md:16`; the same in `M-0187.md:35` and `:37`).
* The code: `MIRROR_SHED_LEVEL = 1` and `MIRROR_SHED_EVERY = 4` (`crates/opts-light-quality/src/ladder.rs:6` and `:8`);
  `mirror_every` is 2 below level 1 and 4 from it (`ladder.rs:50-54`).
* It is a halving of the refresh: levels 1 to 3 keep two mirrors (`ladder.rs:49`) and go from every 2nd to
  every 4th frame. The schedule test expects 8 pictures in 8 frames at level 0 and 4 at levels 1 to 3
  (`crates/opts-bevy/src/mirrors/tests/schedule.rs:123`). Level 1 is inside "level 1 or 2", so no further
  owner answer is needed for this.
* Evidence of a test: the body of `8e925e37` records `ladder::the_ladder_table_is_exact` failing on the
  parent commit (`mirror_every: 2` against `4`). The tests were not run for this note.
* Halving the refresh is not the same as halving the cost. The older custom-mode figures
  (`lod-culling.md` section 3.6) put the extra cost of two mirrors at about 9.2 ms of frame time at rate 2 and
  5.4 ms at rate 4 (about 40 % less), and about 17 ms against 8.5 ms of process CPU. They are one sample set.
* Two consumers to know about. Ambient mirrors follow at twice the interval
  (`crates/opts-bevy/src/mirrors/ambient/mod.rs:45`, `:129-132`), so every 8th frame from level 1; the body of
  `8e925e37` says so. A switched-on virtual-mirror panel still renders every frame
  (`mirrors/virtual_view.rs:5-6`, `mirrors/update/render.rs:84`), so it saves nothing.
* `M-0187.md:46` asks for no ladder change without the owner's recorded approval of Q1. That approval is
  recorded (`M-0187.md:37`).

## OPTS-189

* The decision: "A slightly delayed mirror picture via reprojection (N7) is accepted, provided it is checked
  visually against the noise floor (M-0187)." (`OPTS-189-perf-q10-mirror-lag.md:16`).
* In code: the picture is older because of the 4th-frame cadence above. There is no reprojection code;
  [OPTS-171](../../planning/issues/tasks/OPTS-171-perf-n7-mirror-reprojection.md) tracks it and is open.
* Not done: no record of a visual check was found, of either the slower refresh or reprojection.

## Still open

1. The five-repetition Spandau measurement (OPTS-158, `M-0187.md:43`).
2. The visual check (OPTS-189).
3. Reprojection (OPTS-171). `M-0187.md:44` says "If N7 is pursued", OPTS-171 says it is adopted.
4. Stale text: the "Research (2026-12-24)" sections of OPTS-158, OPTS-180 and OPTS-189, and the notes
   `iss158-2026-12-24.md` and `iss180-2026-12-24.md`, predate `8e925e37` where they say the ladder is unchanged.

## Owner question

Not blocking either verdict: Is it acceptable that the mirrors on other vehicles now refresh only every 8th frame
from level 1, or should they stay at every 4th?

## What the measurement needs (not run here)

**Cost (OPTS-158):**

* Berlin-Spandau, MAN SD77 at the *Rathaus Spandau* entry, driver pose, same build type and quality for every
  run, idle machine (`scripts/measure_gate.py`), no other build or game running.
* Five repetitions of each side with `render.stats` (`--parts` lists the cameras): refresh every 2nd frame
  (before) against every 4th (after), two mirrors, virtual-mirror panels off.
* A way to hold the settings still: in automatic mode the governor moves the level. Custom mode with
  `mirror_count` 2 and `mirror_rate` 2 or 4 isolates the cadence (`lod-culling.md` section 3.6). No way to pin
  an automatic level was verified.
* Report the median and the spread of frame time and process CPU per frame. Compare the extra cost of two
  mirrors with the 5 ms estimate, which needs a run with no mirrors too.

**Visual check (OPTS-189):**

* A fixed pose sequence that includes turning and moving, recorded at full rate (`mirror_every` 1) and at 4,
  compared in the mirror areas against the noise floor of the shadow tests (its value was not looked up),
  and watched in motion for visible lag, by the owner or with the owner's sign-off.
